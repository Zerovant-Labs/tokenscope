//! Built-in HTTP API and web dashboard server (`tokenscope serve`).

use std::{
    collections::HashMap,
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use serde::Deserialize;
use tokenscope_adapter::{GenericBatchSpec, GenericSbfAdapter, findings_to_sarif};
use tokenscope_scan::{
    ScanOptions,
    id::Cluster,
    rpc::{AccountSource, HttpRpc},
};

use crate::commands::CliError;

const INDEX_HTML: &str = include_str!("../../../integration/web/web.html");
const MAX_REQUEST_BYTES: usize = 1024 * 1024;
const MAX_ACTIVE_WORKERS: usize = 8;
const IO_READ_TIMEOUT: Duration = Duration::from_secs(10);
const IO_WRITE_TIMEOUT: Duration = Duration::from_secs(30);
static SBF_RUN_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

struct ScopedTempElf(PathBuf);

impl Drop for ScopedTempElf {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn stage_web_elf(program_id: &str, elf: &[u8]) -> Result<ScopedTempElf, String> {
    let seq = SBF_RUN_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let safe_id: String = program_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(44)
        .collect();
    let path = std::env::temp_dir().join(format!(
        "tokenscope-web-{safe_id}-{}-{seq}.so",
        std::process::id()
    ));
    std::fs::write(&path, elf).map_err(|e| format!("cannot stage bytecode: {e}"))?;
    Ok(ScopedTempElf(path))
}

/// Serialized HTTP response returned by [`route_request`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HttpResponse {
    pub(crate) status: u16,
    pub(crate) reason: &'static str,
    pub(crate) content_type: &'static str,
    pub(crate) cache_control: &'static str,
    pub(crate) body: Vec<u8>,
}

impl HttpResponse {
    fn new(
        status: u16,
        reason: &'static str,
        content_type: &'static str,
        cache_control: &'static str,
        body: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            status,
            reason,
            content_type,
            cache_control,
            body: body.into(),
        }
    }

    fn json(status: u16, reason: &'static str, body: String) -> Self {
        Self::new(
            status,
            reason,
            "application/json; charset=utf-8",
            "no-store",
            body,
        )
    }

    fn error_json(status: u16, reason: &'static str, message: &str) -> Self {
        let body = serde_json::json!({ "error": message }).to_string();
        Self::json(status, reason, body)
    }

    fn write_to(self, stream: &mut impl Write) -> io::Result<()> {
        let header = format!(
            "HTTP/1.1 {} {}\r\n\
             Content-Type: {}\r\n\
             Content-Length: {}\r\n\
             Cache-Control: {}\r\n\
             X-Content-Type-Options: nosniff\r\n\
             Access-Control-Allow-Origin: *\r\n\
             Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
             Access-Control-Allow-Headers: Content-Type\r\n\
             Connection: close\r\n\r\n",
            self.status,
            self.reason,
            self.content_type,
            self.body.len(),
            self.cache_control
        );
        stream.write_all(header.as_bytes())?;
        stream.write_all(&self.body)?;
        stream.flush()
    }
}

#[derive(Debug, Deserialize)]
struct ScanPostBody {
    input: String,
    #[serde(default)]
    cluster: Option<String>,
    #[serde(default)]
    profile_only: bool,
    #[serde(default)]
    idl: Option<serde_json::Value>,
}

/// Bounded worker gate preventing unbounded thread spawning under load.
struct WorkerPermit {
    state: Arc<(Mutex<usize>, Condvar)>,
}

impl WorkerPermit {
    fn try_acquire(state: &Arc<(Mutex<usize>, Condvar)>) -> Option<Self> {
        let mut active = state.0.lock().ok()?;
        if *active >= MAX_ACTIVE_WORKERS {
            return None;
        }
        *active += 1;
        Some(Self {
            state: Arc::clone(state),
        })
    }
}

impl Drop for WorkerPermit {
    fn drop(&mut self) {
        if let Ok(mut active) = self.state.0.lock() {
            *active = active.saturating_sub(1);
            self.state.1.notify_one();
        }
    }
}

/// Bind `addr` and serve requests until the process receives an exit signal or hits an accept error.
pub(crate) fn run(addr: &str, out: &mut dyn Write) -> Result<i32, CliError> {
    let listener = TcpListener::bind(addr)
        .map_err(|e| CliError::Setup(format!("cannot bind `{addr}`: {e}")))?;
    let local = listener
        .local_addr()
        .map(|a| a.to_string())
        .unwrap_or_else(|_| addr.to_string());
    writeln!(out, "TokenScope web scanner listening on http://{local}")?;
    writeln!(
        out,
        "endpoints: GET /  GET /health  GET /api/scan?input=...  GET /api/scan.txt?input=...  POST /api/scan  POST /api/sbf-run"
    )?;
    out.flush()?;
    serve_loop(listener, || Arc::new(HttpRpc::from_env()));
    Ok(crate::EXIT_OK)
}

fn serve_loop<F>(listener: TcpListener, make_source: F)
where
    F: Fn() -> Arc<dyn AccountSource + Send + Sync> + Send + Sync,
{
    let gate = Arc::new((Mutex::new(0usize), Condvar::new()));
    for incoming in listener.incoming() {
        let Ok(mut stream) = incoming else {
            continue;
        };
        let Some(permit) = WorkerPermit::try_acquire(&gate) else {
            let _ = HttpResponse::error_json(
                503,
                "Service Unavailable",
                "scanner busy; retry in a moment",
            )
            .write_to(&mut stream);
            continue;
        };
        let source = make_source();
        std::thread::spawn(move || {
            let _permit = permit;
            handle_connection(&mut stream, source.as_ref());
        });
    }
}

fn handle_connection(stream: &mut TcpStream, source: &dyn AccountSource) {
    let _ = stream.set_read_timeout(Some(IO_READ_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_WRITE_TIMEOUT));
    let resp = match read_http_request(stream) {
        Ok(Some((method, target, body))) => route_request(&method, &target, &body, source),
        Ok(None) => return,
        Err(ReadErr::TooLarge) => {
            HttpResponse::error_json(413, "Payload Too Large", "request exceeds 1 MiB limit")
        }
        Err(ReadErr::Malformed) => {
            HttpResponse::error_json(400, "Bad Request", "malformed HTTP request")
        }
    };
    let _ = resp.write_to(stream);
}

#[derive(Debug)]
enum ReadErr {
    TooLarge,
    Malformed,
}

fn read_http_request(stream: &mut impl Read) -> Result<Option<(String, String, Vec<u8>)>, ReadErr> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end;
    loop {
        if let Some(pos) = find_header_end(&buf) {
            header_end = pos;
            break;
        }
        if buf.len() >= MAX_REQUEST_BYTES {
            return Err(ReadErr::TooLarge);
        }
        let n = stream.read(&mut tmp).map_err(|_| ReadErr::Malformed)?;
        if n == 0 {
            if buf.is_empty() {
                return Ok(None);
            }
            return Err(ReadErr::Malformed);
        }
        buf.extend_from_slice(&tmp[..n]);
    }
    if buf.len() > MAX_REQUEST_BYTES {
        return Err(ReadErr::TooLarge);
    }

    let head = std::str::from_utf8(&buf[..header_end]).map_err(|_| ReadErr::Malformed)?;
    let mut lines = head.split("\r\n");
    let req_line = lines.next().ok_or(ReadErr::Malformed)?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next().ok_or(ReadErr::Malformed)?.to_string();
    let target = parts.next().ok_or(ReadErr::Malformed)?.to_string();

    let mut content_len: usize = 0;
    for line in lines {
        if let Some((k, v)) = line.split_once(':')
            && k.trim().eq_ignore_ascii_case("content-length")
        {
            content_len = v.trim().parse().map_err(|_| ReadErr::Malformed)?;
        }
    }
    if content_len > MAX_REQUEST_BYTES.saturating_sub(header_end + 4) {
        return Err(ReadErr::TooLarge);
    }

    let mut body = buf[header_end + 4..].to_vec();
    while body.len() < content_len {
        let remaining = content_len - body.len();
        let to_read = remaining.min(tmp.len());
        let n = stream
            .read(&mut tmp[..to_read])
            .map_err(|_| ReadErr::Malformed)?;
        if n == 0 {
            return Err(ReadErr::Malformed);
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_len);
    Ok(Some((method, target, body)))
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

/// Route one parsed HTTP request against `source`.
pub(crate) fn route_request(
    method: &str,
    target: &str,
    body: &[u8],
    source: &dyn AccountSource,
) -> HttpResponse {
    if method.eq_ignore_ascii_case("OPTIONS") {
        return HttpResponse::new(
            204,
            "No Content",
            "text/plain; charset=utf-8",
            "no-store",
            Vec::new(),
        );
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    match (method, path) {
        ("GET", "/" | "/index.html") => HttpResponse::new(
            200,
            "OK",
            "text/html; charset=utf-8",
            "no-cache",
            INDEX_HTML.as_bytes().to_vec(),
        ),
        ("GET", "/health") => HttpResponse::json(
            200,
            "OK",
            serde_json::json!({
                "ok": true,
                "service": "tokenscope",
                "version": env!("CARGO_PKG_VERSION"),
            })
            .to_string(),
        ),
        ("GET", "/api/scan") => handle_get_scan(query, false, source),
        ("GET", "/api/scan.txt") => handle_get_scan(query, true, source),
        ("POST", "/api/scan") => handle_post_scan(body, source),
        ("POST", "/api/sbf-run") => handle_post_sbf_run(body, source),
        (_, "/" | "/index.html" | "/health" | "/api/scan" | "/api/scan.txt" | "/api/sbf-run") => {
            HttpResponse::error_json(405, "Method Not Allowed", "unsupported HTTP method")
        }
        _ => HttpResponse::error_json(404, "Not Found", "unknown endpoint"),
    }
}

fn parse_cluster(raw: Option<&str>) -> Result<Option<Cluster>, String> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(c) => Cluster::from_hint(c)
            .map(Some)
            .ok_or_else(|| format!("unknown cluster `{c}`; expected mainnet, devnet or testnet")),
    }
}

fn handle_get_scan(query: &str, as_text: bool, source: &dyn AccountSource) -> HttpResponse {
    let params = parse_query(query);
    let Some(input) = params.get("input").map(String::as_str) else {
        return HttpResponse::error_json(400, "Bad Request", "missing `input` query parameter");
    };
    let cluster = match parse_cluster(params.get("cluster").map(String::as_str)) {
        Ok(c) => c,
        Err(msg) => return HttpResponse::error_json(400, "Bad Request", &msg),
    };
    let profile_only = params
        .get("profile_only")
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    let report = tokenscope_scan::scan(
        input,
        source,
        &ScanOptions {
            cluster,
            profile_only,
            idl_override: None,
        },
    );
    render_scan_response(&report, as_text)
}

fn handle_post_scan(body: &[u8], source: &dyn AccountSource) -> HttpResponse {
    let req: ScanPostBody = match serde_json::from_slice(body) {
        Ok(r) => r,
        Err(e) => {
            return HttpResponse::error_json(400, "Bad Request", &format!("invalid JSON: {e}"));
        }
    };
    let cluster = match parse_cluster(req.cluster.as_deref()) {
        Ok(c) => c,
        Err(msg) => return HttpResponse::error_json(400, "Bad Request", &msg),
    };
    let report = tokenscope_scan::scan(
        &req.input,
        source,
        &ScanOptions {
            cluster,
            profile_only: req.profile_only,
            idl_override: req.idl,
        },
    );
    render_scan_response(&report, false)
}

fn handle_post_sbf_run(body: &[u8], source: &dyn AccountSource) -> HttpResponse {
    let mut raw: serde_json::Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(e) => {
            return HttpResponse::error_json(400, "Bad Request", &format!("invalid JSON: {e}"));
        }
    };
    let cluster_hint = raw
        .get("cluster")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let cluster = match parse_cluster(cluster_hint.as_deref()) {
        Ok(c) => c,
        Err(msg) => return HttpResponse::error_json(400, "Bad Request", &msg),
    };
    // Allow omitting `config.elf_path` or sending a placeholder string on web requests, while
    // never reading arbitrary filesystem paths on the server.
    if let Some(cfg_obj) = raw.get_mut("config").and_then(|v| v.as_object_mut()) {
        cfg_obj.insert("elf_path".to_string(), serde_json::json!(""));
    }
    let mut batch: GenericBatchSpec = match serde_json::from_value(raw) {
        Ok(b) => b,
        Err(e) => {
            return HttpResponse::error_json(
                400,
                "Bad Request",
                &format!("invalid GenericBatchSpec JSON: {e}"),
            );
        }
    };
    if !batch.config.extra_programs.is_empty() {
        return HttpResponse::error_json(
            400,
            "Bad Request",
            "web SBF spec execution fetches the target bytecode by `config.program_id` and does not accept local filesystem `extra_programs`",
        );
    }
    if batch.calls.len() > 32 || batch.config.setup_calls.len() > 16 || batch.checks.len() > 64 {
        return HttpResponse::error_json(
            400,
            "Bad Request",
            "batch spec exceeds web limits (max 32 calls, 16 setup_calls, 64 checks)",
        );
    }
    let Some(program_id) = batch
        .config
        .program_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
    else {
        return HttpResponse::error_json(
            400,
            "Bad Request",
            "`config.program_id` is required so TokenScope can fetch live executable bytecode from Solana RPC",
        );
    };

    let (resolved_cluster, canonical_pid, elf) =
        match tokenscope_scan::fetch_program_elf(&program_id, cluster, source) {
            Ok(res) => res,
            Err(msg) => return HttpResponse::error_json(400, "Bad Request", &msg),
        };
    let staged = match stage_web_elf(&canonical_pid, &elf) {
        Ok(s) => s,
        Err(msg) => return HttpResponse::error_json(500, "Internal Server Error", &msg),
    };
    batch.config.program_id = Some(canonical_pid.clone());
    batch.config.elf_path = staged.0.clone();

    let exec_res = catch_unwind(AssertUnwindSafe(|| {
        GenericSbfAdapter::new(batch).execute_batch()
    }));
    drop(staged);

    let output = match exec_res {
        Ok(Ok(out)) => out,
        Ok(Err(e)) => return HttpResponse::error_json(400, "Bad Request", &e.to_string()),
        Err(_) => {
            return HttpResponse::error_json(
                400,
                "Bad Request",
                "the SVM aborted while executing this batch spec",
            );
        }
    };
    let sarif = findings_to_sarif(&output.findings, &format!("{}.spec.json", output.target_id));
    match serde_json::to_string_pretty(&serde_json::json!({
        "ok": true,
        "cluster": resolved_cluster.name(),
        "program_id": canonical_pid,
        "output": output,
        "sarif": sarif,
    })) {
        Ok(json) => HttpResponse::json(200, "OK", json),
        Err(e) => HttpResponse::error_json(500, "Internal Server Error", &e.to_string()),
    }
}

fn render_scan_response(report: &tokenscope_scan::ScanReport, as_text: bool) -> HttpResponse {
    if as_text {
        HttpResponse::new(
            200,
            "OK",
            "text/plain; charset=utf-8",
            "no-store",
            tokenscope_scan::render_text(report),
        )
    } else {
        match serde_json::to_string_pretty(report) {
            Ok(json) => HttpResponse::json(200, "OK", json),
            Err(e) => HttpResponse::error_json(500, "Internal Server Error", &e.to_string()),
        }
    }
}

fn parse_query(query: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for pair in query.split('&').filter(|s| !s.is_empty()) {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        out.insert(url_decode(k), url_decode(v));
    }
    out
}

fn url_decode(raw: &str) -> String {
    let mut bytes = Vec::with_capacity(raw.len());
    let src = raw.as_bytes();
    let mut i = 0;
    while i < src.len() {
        match src[i] {
            b'+' => {
                bytes.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < src.len() => {
                if let Some(b) = hex_byte(src[i + 1], src[i + 2]) {
                    bytes.push(b);
                    i += 3;
                    continue;
                }
                bytes.push(b'%');
                i += 1;
            }
            b => {
                bytes.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn hex_byte(hi: u8, lo: u8) -> Option<u8> {
    let hex = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    };
    Some((hex(hi)? << 4) | hex(lo)?)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use tokenscope_scan::rpc::{RpcAccount, RpcError};

    use super::*;

    struct EmptyRpc;

    impl AccountSource for EmptyRpc {
        fn get_account(
            &self,
            _cluster: Cluster,
            _address: &str,
        ) -> Result<Option<RpcAccount>, RpcError> {
            Ok(None)
        }
    }

    #[test]
    fn root_health_and_options_respond_cleanly() {
        let root = route_request("GET", "/", b"", &EmptyRpc);
        assert_eq!(root.status, 200);
        assert!(root.content_type.starts_with("text/html"));
        let index = route_request("GET", "/index.html", b"", &EmptyRpc);
        assert_eq!(root, index);
        let digest = tokenscope_executor::sha256_hex(&root.body);
        assert_eq!(
            format!("{digest}  web.html\n"),
            include_str!("../../../integration/web/SHA256SUMS")
        );
        let html = std::str::from_utf8(&root.body).unwrap();
        assert!(html.contains("TokenScope Scanner") && html.contains("/api/scan"));

        let health = route_request("GET", "/health", b"", &EmptyRpc);
        assert_eq!(health.status, 200);
        let hv: serde_json::Value = serde_json::from_slice(&health.body).unwrap();
        assert_eq!(hv["ok"], true);

        let opt = route_request("OPTIONS", "/api/scan", b"", &EmptyRpc);
        assert_eq!(opt.status, 204);
    }

    #[test]
    fn api_scan_decodes_explorer_urls_and_handles_post_and_errors() {
        let q = "/api/scan?input=https%3A%2F%2Fexplorer.solana.com%2Faddress%2F11111111111111111111111111111111%3Fcluster%3Ddevnet";
        let resp = route_request("GET", q, b"", &EmptyRpc);
        assert_eq!(resp.status, 200);
        let v: serde_json::Value = serde_json::from_slice(&resp.body).unwrap();
        assert_eq!(v["address"], "11111111111111111111111111111111");
        assert_eq!(v["cluster_hint"], "devnet");
        assert_eq!(v["status"], "not_found");

        let txt = route_request(
            "GET",
            "/api/scan.txt?input=TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb&cluster=mainnet",
            b"",
            &EmptyRpc,
        );
        assert_eq!(txt.status, 200);
        assert!(txt.content_type.starts_with("text/plain"));
        assert!(
            std::str::from_utf8(&txt.body)
                .unwrap()
                .contains("NOT FOUND")
        );

        let post = route_request(
            "POST",
            "/api/scan",
            br#"{"input":"bad-id","cluster":"devnet"}"#,
            &EmptyRpc,
        );
        assert_eq!(post.status, 200);
        let pv: serde_json::Value = serde_json::from_slice(&post.body).unwrap();
        assert_eq!(pv["status"], "invalid_input");

        let bad_cluster = route_request(
            "GET",
            "/api/scan?input=11111111111111111111111111111111&cluster=mars",
            b"",
            &EmptyRpc,
        );
        assert_eq!(bad_cluster.status, 400);

        let missing = route_request("GET", "/api/scan", b"", &EmptyRpc);
        assert_eq!(missing.status, 400);
    }

    #[test]
    fn http_framing_parses_content_length_and_rejects_oversize() {
        let raw = b"POST /api/scan HTTP/1.1\r\nHost: localhost\r\nContent-Length: 16\r\n\r\n{\"input\":\"abc\"}!";
        let mut cur = Cursor::new(&raw[..]);
        let (method, target, body) = read_http_request(&mut cur).unwrap().unwrap();
        assert_eq!(method, "POST");
        assert_eq!(target, "/api/scan");
        assert_eq!(body, b"{\"input\":\"abc\"}!");

        let huge = format!(
            "POST /api/scan HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_REQUEST_BYTES + 1
        );
        let mut hcur = Cursor::new(huge.as_bytes());
        assert!(matches!(
            read_http_request(&mut hcur),
            Err(ReadErr::TooLarge)
        ));
    }

    #[test]
    fn serve_over_real_tcp_loopback_responds_to_requests() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                handle_connection(&mut stream, &EmptyRpc);
            }
        });
        let mut conn = TcpStream::connect(addr).unwrap();
        conn.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut resp = String::new();
        conn.read_to_string(&mut resp).unwrap();
        assert!(resp.starts_with("HTTP/1.1 200 OK"), "{resp}");
        assert!(resp.contains("\"ok\":true"), "{resp}");
    }

    #[test]
    fn api_sbf_run_executes_real_elf_from_rpc_and_rejects_local_paths() {
        struct EscRpc(String, Vec<u8>);
        impl AccountSource for EscRpc {
            fn get_account(
                &self,
                cluster: Cluster,
                address: &str,
            ) -> Result<Option<RpcAccount>, RpcError> {
                if cluster == Cluster::Devnet && address == self.0 {
                    return Ok(Some(RpcAccount {
                        owner: tokenscope_scan::classify::BPF_LOADER_2.to_string(),
                        executable: true,
                        lamports: 1_000_000,
                        data: self.1.clone(),
                    }));
                }
                Ok(None)
            }
        }
        let elf_path = tokenscope_adapter::default_program_dir().join("demo_escrow_vulnerable.so");
        let elf = std::fs::read(&elf_path).expect("demo_escrow_vulnerable.so");
        let pid = "BYNHabimxQiTqDbRwvjMxvdQsHZfEq2Em8A1BcMah258".to_string();
        let rpc = EscRpc(pid.clone(), elf);

        let missing_pid = br#"{"config":{"target_id":"x","elf_path":"/etc/passwd"}}"#;
        let bad = route_request("POST", "/api/sbf-run", missing_pid, &rpc);
        assert_eq!(bad.status, 400);

        let spec = serde_json::json!({
            "cluster": "devnet",
            "config": {
                "target_id": "web-escrow",
                "program_id": pid,
                "elf_path": "/etc/passwd",
                "mints": [{ "label": "mint", "decimals": 6, "transfer_fee_bp": 200 }],
                "accounts": [
                    { "label": "depositor", "role": "depositor", "kind": "system" },
                    {
                        "label": "escrow_state",
                        "role": "protocol",
                        "kind": "program_owned",
                        "owner_label": "target",
                        "space": 105,
                        "u64_fields": [{ "name": "escrow_recorded", "offset": 97, "kind": "liability", "asset": "mint" }],
                        "authority_offsets": [1]
                    },
                    {
                        "label": "escrow_authority",
                        "role": "protocol",
                        "kind": "pda",
                        "pda_seeds": [{ "kind": "utf8", "value": "escrow" }, { "kind": "account", "label": "escrow_state" }]
                    },
                    { "label": "vault", "role": "vault", "kind": "token", "mint": "mint", "owner_label": "escrow_authority", "initial_amount": 0 },
                    { "label": "depositor_source", "role": "depositor", "kind": "token", "mint": "mint", "owner_label": "depositor", "initial_amount": 10000 }
                ],
                "setup_calls": [{
                    "fn_name": "init",
                    "caller_label": "depositor",
                    "caller_role": "depositor",
                    "data_hex": "00",
                    "accounts": [
                        { "label": "escrow_state", "is_writable": true },
                        { "label": "depositor", "is_signer": true },
                        { "label": "mint" },
                        { "label": "vault" }
                    ]
                }]
            },
            "calls": [{
                "fn_name": "deposit",
                "caller_label": "depositor",
                "caller_role": "depositor",
                "data_hex": "01e803000000000000",
                "accounts": [
                    { "label": "escrow_state", "is_writable": true },
                    { "label": "depositor", "is_signer": true },
                    { "label": "depositor_source", "is_writable": true },
                    { "label": "vault", "is_writable": true },
                    { "label": "mint" },
                    { "label": "token2022" }
                ]
            }],
            "checks": [{
                "id": "INV-ACCT-001",
                "title": "Credited liability equals vault received tokens",
                "severity": "error",
                "step": "deposit",
                "must_succeed": true,
                "op": "eq",
                "left": { "account": "escrow_state", "kind": "liability", "measure": "delta" },
                "right": { "account": "vault", "kind": "balance", "measure": "delta" }
            }]
        });
        let body = serde_json::to_vec(&spec).unwrap();
        let ok = route_request("POST", "/api/sbf-run", &body, &rpc);
        assert_eq!(ok.status, 200, "{}", String::from_utf8_lossy(&ok.body));
        let v: serde_json::Value = serde_json::from_slice(&ok.body).unwrap();
        assert_eq!(v["ok"], true);
        assert_eq!(v["cluster"], "devnet");
        assert_eq!(v["output"]["findings"].as_array().unwrap().len(), 1);
        assert_eq!(v["output"]["findings"][0]["rule_id"], "INV-ACCT-001");
        assert_eq!(v["sarif"]["version"], "2.1.0");
    }
}
