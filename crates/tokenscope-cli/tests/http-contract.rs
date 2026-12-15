//! HTTP contract v1 tests for `tokenscope serve` (V17).
//!
//! Every test starts the real binary on a loopback port and talks to it over a raw socket, so it
//! checks what a caller sees. Requests are synthetic. All RPC endpoints point at a closed
//! loopback port, so nothing leaves the machine and no scan or execution reaches a real network.
//! Component evidence for the scanner's own sample pack (SCAN-V1) is separate: the pinned Scan
//! revision predates it, so these tests round-trip provider output through the pinned
//! `ScanReport` type instead.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, ChildStdout, Command, Stdio},
};

use serde_json::Value;

const TOKEN: &str = "synthetic-token-0123456789";
const CLOSED_PORT_RPC: &str = "http://127.0.0.1:9";
const EMBEDDED_PAGE: &[u8] = include_bytes!("../../../integration/web/web.html");
const SCAN_REPORT_KEYS: [&str; 15] = [
    "input",
    "status",
    "summary",
    "address",
    "cluster_hint",
    "cluster",
    "found_on",
    "known_name",
    "input_error",
    "program",
    "idl",
    "idl_note",
    "notes",
    "autoscan",
    "rpc_errors",
];

fn command(env: &[(&str, &str)]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tokenscope"));
    cmd.args(["serve", "--bind", "127.0.0.1:0"]);
    for var in [
        "TOKENSCOPE_SERVE_TOKEN",
        "TOKENSCOPE_SERVE_ALLOW_ORIGINS",
        "TOKENSCOPE_SERVE_RATE_LIMIT",
        "TOKENSCOPE_SERVE_MODE",
        "TOKENSCOPE_SERVE_EXECUTION",
    ] {
        cmd.env_remove(var);
    }
    for var in [
        "TOKENSCOPE_RPC_MAINNET",
        "TOKENSCOPE_RPC_DEVNET",
        "TOKENSCOPE_RPC_TESTNET",
    ] {
        cmd.env(var, CLOSED_PORT_RPC);
    }
    cmd.envs(env.iter().copied());
    cmd
}

struct Server {
    child: Child,
    addr: String,
    banner: Vec<String>,
    // Keeps the pipe open so the server never sees a closed stdout.
    _stdout: BufReader<ChildStdout>,
}

impl Server {
    fn start(env: &[(&str, &str)]) -> Self {
        let mut child = command(env)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start tokenscope serve");
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let mut banner = Vec::new();
        let addr = loop {
            let mut line = String::new();
            let n = stdout
                .read_line(&mut line)
                .expect("read the startup banner");
            assert!(n > 0, "server exited before listening: {banner:?}");
            let line = line.trim_end().to_string();
            let found = line
                .split("listening on http://")
                .nth(1)
                .map(str::to_string);
            banner.push(line);
            if let Some(addr) = found {
                break addr;
            }
        };
        // The next line lists the endpoints. Policy and warning lines follow it.
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        banner.push(line.trim_end().to_string());
        if env.iter().any(|(k, _)| k.starts_with("TOKENSCOPE_SERVE_")) {
            let mut line = String::new();
            stdout.read_line(&mut line).unwrap();
            banner.push(line.trim_end().to_string());
        }
        Self {
            child,
            addr,
            banner,
            _stdout: stdout,
        }
    }

    fn send(&self, raw: &[u8]) -> Response {
        let mut conn = TcpStream::connect(&self.addr).expect("connect");
        conn.write_all(raw).unwrap();
        let mut bytes = Vec::new();
        conn.read_to_end(&mut bytes).unwrap();
        Response::parse(&bytes)
    }

    fn request(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Response {
        let mut raw = format!("{method} {path} HTTP/1.1\r\nHost: {}\r\n", self.addr);
        for (k, v) in headers {
            raw.push_str(&format!("{k}: {v}\r\n"));
        }
        if !body.is_empty() {
            raw.push_str(&format!("Content-Length: {}\r\n", body.len()));
        }
        raw.push_str("Connection: close\r\n\r\n");
        let mut bytes = raw.into_bytes();
        bytes.extend_from_slice(body);
        self.send(&bytes)
    }

    fn get(&self, path: &str) -> Response {
        self.request("GET", path, &[], b"")
    }

    fn post(&self, path: &str, body: &[u8]) -> Response {
        self.request("POST", path, &[("Content-Type", "application/json")], body)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Response {
    fn parse(bytes: &[u8]) -> Self {
        let split = bytes
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("response head");
        let head = std::str::from_utf8(&bytes[..split]).unwrap();
        let mut lines = head.split("\r\n");
        let status = lines
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        let headers = lines
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
            .collect();
        Self {
            status,
            headers,
            body: bytes[split + 4..].to_vec(),
        }
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("JSON body")
    }

    fn error(&self) -> String {
        self.json()["error"]
            .as_str()
            .expect("error message")
            .to_string()
    }
}

const SCAN_INVALID: &str = "/api/scan?input=not-an-address";
const SCAN_VALID: &str = "/api/scan?input=11111111111111111111111111111111&cluster=devnet";

// ---- HTTP contract v1, default behavior ----

#[test]
fn root_and_index_serve_the_embedded_page() {
    let server = Server::start(&[]);
    let root = server.get("/");
    let index = server.get("/index.html");
    assert_eq!(root.status, 200);
    assert_eq!(root.body, EMBEDDED_PAGE);
    assert_eq!(index.body, root.body);
    assert_eq!(
        root.header("Content-Type"),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(root.header("Cache-Control"), Some("no-cache"));
}

#[test]
fn health_reports_liveness_and_nothing_else() {
    let server = Server::start(&[]);
    let health = server.get("/health");
    assert_eq!(health.status, 200);
    assert_eq!(
        health.json(),
        serde_json::json!({"ok": true, "service": "tokenscope", "version": env!("CARGO_PKG_VERSION")})
    );
    assert_eq!(health.header("Cache-Control"), Some("no-store"));
}

#[test]
fn options_answers_204_with_the_documented_cors_headers_on_any_path() {
    let server = Server::start(&[]);
    for path in ["/", "/api/scan", "/api/sbf-run", "/nope"] {
        let resp = server.request("OPTIONS", path, &[], b"");
        assert_eq!(resp.status, 204, "{path}");
        assert!(resp.body.is_empty(), "{path}");
        assert_eq!(resp.header("Access-Control-Allow-Origin"), Some("*"));
        assert_eq!(
            resp.header("Access-Control-Allow-Methods"),
            Some("GET, POST, OPTIONS")
        );
        assert_eq!(
            resp.header("Access-Control-Allow-Headers"),
            Some("Content-Type")
        );
    }
}

#[test]
fn every_response_carries_the_documented_security_headers() {
    let server = Server::start(&[]);
    let responses = [
        server.get("/"),
        server.get("/health"),
        server.get(SCAN_INVALID),
        server.get("/api/scan"),
        server.get("/missing"),
        server.request("POST", "/health", &[], b""),
    ];
    for resp in &responses {
        assert_eq!(
            resp.header("X-Content-Type-Options"),
            Some("nosniff"),
            "{}",
            resp.status
        );
        assert_eq!(
            resp.header("Access-Control-Allow-Origin"),
            Some("*"),
            "{}",
            resp.status
        );
    }
    for resp in &responses[2..] {
        assert_eq!(
            resp.header("Cache-Control"),
            Some("no-store"),
            "{}",
            resp.status
        );
    }
}

#[test]
fn scan_routes_return_documented_statuses_and_error_bodies() {
    let server = Server::start(&[]);

    let missing = server.get("/api/scan");
    assert_eq!(missing.status, 400);
    assert!(missing.error().contains("input"));
    let cluster = server.get("/api/scan?input=11111111111111111111111111111111&cluster=mars");
    assert_eq!(cluster.status, 400);
    assert!(cluster.error().contains("mainnet, devnet or testnet"));
    assert_eq!(server.post("/api/scan", b"{").status, 400);

    // An application status travels in a 200 body.
    let invalid = server.get(SCAN_INVALID);
    assert_eq!(invalid.status, 200);
    assert_eq!(invalid.json()["status"], "invalid_input");
    let posted = server.post("/api/scan", br#"{"input":"bad-id","cluster":"devnet"}"#);
    assert_eq!(posted.status, 200);
    assert_eq!(posted.json()["status"], "invalid_input");

    let text = server.get("/api/scan.txt?input=not-an-address");
    assert_eq!(text.status, 200);
    assert!(
        text.header("Content-Type")
            .unwrap()
            .starts_with("text/plain")
    );
}

#[test]
fn a_scan_report_carries_the_documented_keys_and_round_trips_the_pinned_scan_type() {
    let server = Server::start(&[]);
    // An unreachable RPC endpoint is an application status in a 200 response.
    let unreachable = server.get(SCAN_VALID);
    assert_eq!(unreachable.status, 200);
    let body = unreachable.json();
    assert_eq!(body["status"], "rpc_error");
    assert!(body["rpc_errors"].as_array().is_some_and(|e| !e.is_empty()));

    for resp in [server.get(SCAN_INVALID), unreachable] {
        let value = resp.json();
        let mut keys: Vec<_> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        let mut want: Vec<_> = SCAN_REPORT_KEYS.iter().map(ToString::to_string).collect();
        want.sort();
        assert_eq!(keys, want);

        // The provider carries the Scan crate's report unchanged: no field is added or lost.
        let report: tokenscope_scan::ScanReport = serde_json::from_slice(&resp.body).unwrap();
        assert_eq!(serde_json::to_value(&report).unwrap(), value);
    }
}

#[test]
fn the_execution_route_rejects_unsafe_specs_before_any_fetch() {
    let server = Server::start(&[]);

    let no_program = server.post(
        "/api/sbf-run",
        br#"{"config":{"target_id":"x","elf_path":"/etc/passwd"}}"#,
    );
    assert_eq!(no_program.status, 400);
    assert!(no_program.error().contains("config.program_id"));
    assert_eq!(server.post("/api/sbf-run", b"not json").status, 400);

    let companions = server.post(
        "/api/sbf-run",
        br#"{"config":{"target_id":"x","program_id":"11111111111111111111111111111111","extra_programs":[{"label":"p","program_id":"11111111111111111111111111111111","elf_path":"/etc/passwd"}]},"calls":[]}"#,
    );
    assert_eq!(companions.status, 400);
    assert!(companions.error().contains("extra_programs"));

    let call = r#"{"fn_name":"f","caller_label":"a","caller_role":"depositor","data_hex":"00","accounts":[]}"#;
    let calls = vec![call; 33].join(",");
    let oversized = server.post(
        "/api/sbf-run",
        format!(r#"{{"config":{{"target_id":"x","program_id":"11111111111111111111111111111111"}},"calls":[{calls}]}}"#).as_bytes(),
    );
    assert_eq!(oversized.status, 400);
    assert!(
        oversized
            .error()
            .contains("max 32 calls, 16 setup_calls, 64 checks")
    );

    // A well-formed spec stops at the unreachable RPC. Nothing executes.
    let unreachable = server.post(
        "/api/sbf-run",
        br#"{"cluster":"devnet","config":{"target_id":"x","program_id":"11111111111111111111111111111111"},"calls":[]}"#,
    );
    assert_eq!(unreachable.status, 400);
    assert!(unreachable.error().contains("devnet RPC"));
}

#[test]
fn unknown_paths_unsupported_methods_and_bad_framing_are_refused() {
    let server = Server::start(&[]);
    assert_eq!(server.get("/missing").status, 404);
    assert_eq!(server.get("/api/nope").status, 404);
    for (method, path) in [
        ("POST", "/health"),
        ("POST", "/"),
        ("PUT", "/api/scan"),
        ("DELETE", "/api/sbf-run"),
    ] {
        let resp = server.request(method, path, &[], b"");
        assert_eq!(resp.status, 405, "{method} {path}");
        assert!(resp.error().contains("unsupported"), "{method} {path}");
    }

    let too_big =
        server.send(b"POST /api/scan HTTP/1.1\r\nHost: x\r\nContent-Length: 1048577\r\n\r\n");
    assert_eq!(too_big.status, 413);
    assert!(too_big.error().contains("1 MiB"));
    let garbage = server.send(b"GARBAGE\r\n\r\n");
    assert_eq!(garbage.status, 400);
}

#[test]
fn with_no_policy_the_provider_keeps_http_v1_access_behavior() {
    let server = Server::start(&[]);
    let hostile = [("Origin", "https://anywhere.example")];
    for _ in 0..40 {
        let resp = server.request("GET", SCAN_INVALID, &hostile, b"");
        assert_eq!(resp.status, 200);
        assert_eq!(resp.header("Access-Control-Allow-Origin"), Some("*"));
    }
    assert!(
        !server.banner.iter().any(|l| l.contains("access policy")),
        "{:?}",
        server.banner
    );
}

// ---- access denial ----

#[test]
fn a_bearer_token_denies_anonymous_api_callers_and_never_appears_in_the_banner() {
    let server = Server::start(&[("TOKENSCOPE_SERVE_TOKEN", TOKEN)]);
    assert!(
        server
            .banner
            .iter()
            .any(|l| l.contains("bearer token required")),
        "{:?}",
        server.banner
    );
    assert!(!server.banner.iter().any(|l| l.contains(TOKEN)));

    let denied = server.get(SCAN_INVALID);
    assert_eq!(denied.status, 401);
    assert_eq!(denied.header("WWW-Authenticate"), Some("Bearer"));
    assert_eq!(denied.error(), "authentication required");
    assert_eq!(server.get("/api/nope").status, 401);
    assert_eq!(server.post("/api/sbf-run", b"{}").status, 401);
    let wrong = server.request(
        "GET",
        SCAN_INVALID,
        &[("Authorization", "Bearer wrong-token-0123456789")],
        b"",
    );
    assert_eq!(wrong.status, 401);
    assert!(!String::from_utf8_lossy(&wrong.body).contains(TOKEN));

    let bearer = format!("Bearer {TOKEN}");
    let ok = server.request("GET", SCAN_INVALID, &[("Authorization", &bearer)], b"");
    assert_eq!(ok.status, 200);
    assert_eq!(server.get("/health").status, 200);
    assert_eq!(server.get("/").status, 200);
}

#[test]
fn an_origin_allowlist_denies_unlisted_browsers() {
    let server = Server::start(&[("TOKENSCOPE_SERVE_ALLOW_ORIGINS", "https://app.example")]);
    let denied = server.request(
        "GET",
        SCAN_INVALID,
        &[("Origin", "https://evil.example")],
        b"",
    );
    assert_eq!(denied.status, 403);
    assert_eq!(denied.error(), "origin not allowed");
    assert_eq!(denied.header("Access-Control-Allow-Origin"), None);
    let run = server.request(
        "POST",
        "/api/sbf-run",
        &[("Origin", "https://evil.example")],
        b"x",
    );
    assert_eq!(run.status, 403);

    let listed = server.request(
        "GET",
        SCAN_INVALID,
        &[("Origin", "https://app.example")],
        b"",
    );
    assert_eq!(listed.status, 200);
    assert_eq!(
        listed.header("Access-Control-Allow-Origin"),
        Some("https://app.example")
    );
    assert_eq!(listed.header("Vary"), Some("Origin"));
    assert_eq!(server.get(SCAN_INVALID).status, 200);
}

#[test]
fn a_rate_limit_refuses_the_request_over_budget() {
    let server = Server::start(&[("TOKENSCOPE_SERVE_RATE_LIMIT", "3")]);
    for _ in 0..3 {
        assert_eq!(server.get(SCAN_INVALID).status, 200);
    }
    let limited = server.get(SCAN_INVALID);
    assert_eq!(limited.status, 429);
    assert_eq!(limited.error(), "rate limit exceeded");
    assert!(
        limited
            .header("Retry-After")
            .unwrap()
            .parse::<u64>()
            .unwrap()
            >= 1
    );
    // Liveness and the page are not counted.
    assert_eq!(server.get("/health").status, 200);
    assert_eq!(server.get("/").status, 200);
}

#[test]
fn disabled_execution_answers_403_and_leaves_scanning_available() {
    let server = Server::start(&[("TOKENSCOPE_SERVE_EXECUTION", "off")]);
    let denied = server.post("/api/sbf-run", br#"{"config":{"target_id":"x"}}"#);
    assert_eq!(denied.status, 403);
    assert_eq!(denied.error(), "execution is disabled by deployment policy");
    assert_eq!(server.get("/api/sbf-run").status, 403);
    assert_eq!(server.get(SCAN_INVALID).status, 200);
}

#[test]
fn public_mode_serves_without_execution_or_wildcard_cors() {
    let server = Server::start(&[
        ("TOKENSCOPE_SERVE_MODE", "public"),
        ("TOKENSCOPE_SERVE_TOKEN", TOKEN),
        ("TOKENSCOPE_SERVE_RATE_LIMIT", "100"),
    ]);
    assert!(
        server
            .banner
            .iter()
            .any(|l| l.contains("public mode") && l.contains("execution off"))
    );
    assert!(!server.banner.iter().any(|l| l.contains(TOKEN)));

    let bearer = format!("Bearer {TOKEN}");
    assert_eq!(server.post("/api/sbf-run", b"{}").status, 401);
    let run = server.request("POST", "/api/sbf-run", &[("Authorization", &bearer)], b"{}");
    assert_eq!(run.status, 403);
    assert_eq!(run.error(), "execution is disabled by deployment policy");
    let scan = server.request("GET", SCAN_INVALID, &[("Authorization", &bearer)], b"");
    assert_eq!(scan.status, 200);
    let evil = server.request(
        "GET",
        SCAN_INVALID,
        &[
            ("Authorization", &bearer),
            ("Origin", "https://evil.example"),
        ],
        b"",
    );
    assert_eq!(evil.status, 403);

    for resp in [scan, server.get("/health"), server.get("/")] {
        assert_ne!(resp.header("Access-Control-Allow-Origin"), Some("*"));
    }
}

#[test]
fn unsafe_or_invalid_policy_refuses_to_start_with_exit_code_3_and_no_secret() {
    let cases: [(&[(&str, &str)], &str); 8] = [
        (
            &[("TOKENSCOPE_SERVE_MODE", "public")],
            "requires TOKENSCOPE_SERVE_TOKEN",
        ),
        (
            &[
                ("TOKENSCOPE_SERVE_MODE", "public"),
                ("TOKENSCOPE_SERVE_TOKEN", TOKEN),
            ],
            "requires TOKENSCOPE_SERVE_RATE_LIMIT",
        ),
        (
            &[
                ("TOKENSCOPE_SERVE_MODE", "public"),
                ("TOKENSCOPE_SERVE_TOKEN", TOKEN),
                ("TOKENSCOPE_SERVE_RATE_LIMIT", "5"),
                ("TOKENSCOPE_SERVE_EXECUTION", "on"),
            ],
            "hosted execution is not enabled",
        ),
        (
            &[
                ("TOKENSCOPE_SERVE_MODE", "public"),
                ("TOKENSCOPE_SERVE_TOKEN", TOKEN),
                ("TOKENSCOPE_SERVE_RATE_LIMIT", "5"),
                ("TOKENSCOPE_SERVE_ALLOW_ORIGINS", "*"),
            ],
            "explicit origin list",
        ),
        (&[("TOKENSCOPE_SERVE_TOKEN", "short")], "at least 16"),
        (&[("TOKENSCOPE_SERVE_RATE_LIMIT", "0")], "at least 1"),
        (
            &[("TOKENSCOPE_SERVE_MODE", "hosted")],
            "`local` or `public`",
        ),
        (
            &[("TOKENSCOPE_SERVE_ALLOW_ORIGINS", "app.example")],
            "http(s)://host",
        ),
    ];
    for (env, message) in cases {
        let out = command(env).output().expect("run tokenscope serve");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(3), "{env:?}\n{stderr}");
        assert!(stderr.contains(message), "{env:?}\n{stderr}");
        assert!(!stderr.contains(TOKEN) && !String::from_utf8_lossy(&out.stdout).contains(TOKEN));
    }
}
