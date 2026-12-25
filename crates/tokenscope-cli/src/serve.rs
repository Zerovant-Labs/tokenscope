//! Built-in HTTP API and web dashboard server (`tokenscope serve`).

use std::borrow::Cow;
use std::{
    collections::HashMap,
    fmt,
    io::{self, Read, Write},
    net::{IpAddr, Ipv4Addr, Shutdown, TcpListener, TcpStream},
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

use serde::Deserialize;
use tokenscope_adapter::{GenericBatchSpec, GenericSbfAdapter, findings_to_sarif};
use tokenscope_scan::{
    ScanOptions,
    id::Cluster,
    rpc::{AccountSource, HttpRpc},
};

use crate::commands::CliError;

use crate::{isolate::Isolation, ops::Stats};

use crate::api_views;

pub(crate) const INDEX_HTML: &str = include_str!("../../../integration/web/web.html");
const MAX_REQUEST_BYTES: usize = 1024 * 1024;
const MAX_ACTIVE_WORKERS: usize = 8;
const IO_READ_TIMEOUT: Duration = Duration::from_secs(10);
const IO_WRITE_TIMEOUT: Duration = Duration::from_secs(30);
static SBF_RUN_TMP_SEQ: AtomicU64 = AtomicU64::new(0);
/// Connections waiting for the overload reply. A full queue drops the connection.
const SHED_QUEUE: usize = 64;
const SHED_WORKERS: usize = 2;
/// Total time one shed connection may hold a responder, and the most request bytes it reads.
const SHED_DEADLINE: Duration = Duration::from_millis(500);
const SHED_READ_LIMIT: usize = 64 * 1024;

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
/// Which `Access-Control-Allow-Origin` a response carries. `Wildcard` is the HTTP v1 default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AllowOrigin {
    Wildcard,
    Origin(String),
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HttpResponse {
    pub(crate) status: u16,
    pub(crate) reason: Cow<'static, str>,
    pub(crate) content_type: Cow<'static, str>,
    pub(crate) cache_control: Cow<'static, str>,
    pub(crate) body: Vec<u8>,
    pub(crate) allow_origin: AllowOrigin,
    pub(crate) extra_headers: Vec<(&'static str, String)>,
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
            reason: reason.into(),
            content_type: content_type.into(),
            cache_control: cache_control.into(),
            body: body.into(),
            allow_origin: AllowOrigin::Wildcard,
            extra_headers: Vec::new(),
        }
    }

    fn with_header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.extra_headers.push((name, value.into()));
        self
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

    /// A response a worker process produced.
    pub(crate) fn from_worker(
        status: u16,
        reason: String,
        content_type: String,
        cache_control: String,
        body: Vec<u8>,
    ) -> Self {
        let mut response = Self::new(status, "", "", "", body);
        response.reason = reason.into();
        response.content_type = content_type.into();
        response.cache_control = cache_control.into();
        response
    }

    pub(crate) fn error_json(status: u16, reason: &'static str, message: &str) -> Self {
        let body = serde_json::json!({ "error": message }).to_string();
        Self::json(status, reason, body)
    }

    fn write_to(self, stream: &mut impl Write) -> io::Result<()> {
        let mut header = format!(
            "HTTP/1.1 {} {}\r\n\
             Content-Type: {}\r\n\
             Content-Length: {}\r\n\
             Cache-Control: {}\r\n\
             X-Content-Type-Options: nosniff\r\n",
            self.status,
            self.reason,
            self.content_type,
            self.body.len(),
            self.cache_control
        );
        match &self.allow_origin {
            AllowOrigin::Wildcard => header.push_str(
                "Access-Control-Allow-Origin: *\r\n\
                 Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
                 Access-Control-Allow-Headers: Content-Type\r\n",
            ),
            AllowOrigin::Origin(origin) => {
                header.push_str(&format!(
                    "Access-Control-Allow-Origin: {origin}\r\n\
                     Vary: Origin\r\n\
                     Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
                     Access-Control-Allow-Headers: Content-Type, Authorization\r\n"
                ));
            }
            AllowOrigin::None => header.push_str("Vary: Origin\r\n"),
        }
        for (name, value) in &self.extra_headers {
            header.push_str(&format!("{name}: {value}\r\n"));
        }
        header.push_str("Connection: close\r\n\r\n");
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
/// Environment variable: comma-separated browser origins allowed to call `/api/*`, or `*`.
const ENV_ALLOW_ORIGINS: &str = "TOKENSCOPE_SERVE_ALLOW_ORIGINS";
/// Environment variable: bearer token that `/api/*` requests must present.
const ENV_TOKEN: &str = "TOKENSCOPE_SERVE_TOKEN";
/// Environment variable: maximum `/api/*` requests per peer address per minute.
const ENV_RATE_LIMIT: &str = "TOKENSCOPE_SERVE_RATE_LIMIT";
/// Environment variable: `local` (default, HTTP v1 behavior) or `public` (restricted).
const ENV_MODE: &str = "TOKENSCOPE_SERVE_MODE";
/// Environment variable: `on` or `off`. Defaults to `on` in local mode and `off` in public mode.
const ENV_EXECUTION: &str = "TOKENSCOPE_SERVE_EXECUTION";
const MIN_TOKEN_BYTES: usize = 16;
const RATE_WINDOW: Duration = Duration::from_secs(60);
const MAX_TRACKED_PEERS: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
enum OriginPolicy {
    /// HTTP v1 default: any origin may read responses.
    Any,
    /// Only listed origins, and the page's own origin, may call the API from a browser.
    List(Vec<String>),
}

/// Request access policy, read from the environment at startup. With nothing set the provider
/// behaves exactly as HTTP v1 documents. The policy establishes no customer-level
/// authorization: a bearer token proves possession of one shared secret.
#[derive(Clone)]
pub(crate) struct AccessPolicy {
    origins: OriginPolicy,
    token: Option<String>,
    rate_per_minute: Option<u32>,
    /// Public mode: execution stays off and startup demands a token and a rate limit.
    public: bool,
    /// Whether `POST /api/sbf-run`, the execution route, is served.
    execution: bool,
}

impl Default for AccessPolicy {
    fn default() -> Self {
        Self {
            origins: OriginPolicy::Any,
            token: None,
            rate_per_minute: None,
            public: false,
            execution: true,
        }
    }
}

/// Raw policy settings before validation.
#[derive(Default)]
struct Settings<'a> {
    origins: Option<&'a str>,
    token: Option<&'a str>,
    rate: Option<&'a str>,
    mode: Option<&'a str>,
    execution: Option<&'a str>,
}

// The token must never reach a log or a panic message.
impl fmt::Debug for AccessPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessPolicy")
            .field("origins", &self.origins)
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .field("rate_per_minute", &self.rate_per_minute)
            .field("public", &self.public)
            .field("execution", &self.execution)
            .finish()
    }
}

fn env_value(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn valid_origin(origin: &str) -> bool {
    let Some(rest) = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
    else {
        return false;
    };
    !rest.is_empty()
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'))
}

impl AccessPolicy {
    pub(crate) fn from_env() -> Result<Self, String> {
        Self::from_settings(&Settings {
            origins: env_value(ENV_ALLOW_ORIGINS).as_deref(),
            token: env_value(ENV_TOKEN).as_deref(),
            rate: env_value(ENV_RATE_LIMIT).as_deref(),
            mode: env_value(ENV_MODE).as_deref(),
            execution: env_value(ENV_EXECUTION).as_deref(),
        })
    }

    #[cfg(test)]
    fn from_values(
        origins: Option<&str>,
        token: Option<&str>,
        rate: Option<&str>,
    ) -> Result<Self, String> {
        Self::from_settings(&Settings {
            origins,
            token,
            rate,
            ..Settings::default()
        })
    }

    fn from_settings(settings: &Settings<'_>) -> Result<Self, String> {
        let Settings {
            origins,
            token,
            rate,
            mode,
            execution,
        } = *settings;
        let public = match mode {
            None => false,
            Some(m) if m.eq_ignore_ascii_case("local") => false,
            Some(m) if m.eq_ignore_ascii_case("public") => true,
            Some(_) => return Err(format!("{ENV_MODE} must be `local` or `public`")),
        };
        let execution = match execution {
            None => !public,
            Some(v) if v.eq_ignore_ascii_case("on") => true,
            Some(v) if v.eq_ignore_ascii_case("off") => false,
            Some(_) => return Err(format!("{ENV_EXECUTION} must be `on` or `off`")),
        };
        if public && execution {
            return Err(format!(
                "{ENV_MODE}=public cannot enable execution; hosted execution is not enabled by this service"
            ));
        }
        if public && origins.is_some_and(|l| l.split(',').any(|o| o.trim() == "*")) {
            return Err(format!(
                "{ENV_MODE}=public needs an explicit origin list, not `*`"
            ));
        }
        let origins = match origins {
            None if public => OriginPolicy::List(Vec::new()),
            None => OriginPolicy::Any,
            Some(list) => {
                let items: Vec<String> = list
                    .split(',')
                    .map(|o| o.trim().to_ascii_lowercase())
                    .filter(|o| !o.is_empty())
                    .collect();
                if items == ["*"] {
                    OriginPolicy::Any
                } else {
                    if items.is_empty() {
                        return Err(format!("{ENV_ALLOW_ORIGINS} lists no origin"));
                    }
                    if let Some(bad) = items.iter().find(|o| !valid_origin(o)) {
                        return Err(format!(
                            "{ENV_ALLOW_ORIGINS} entry `{bad}` must be `*` alone or http(s)://host[:port]"
                        ));
                    }
                    OriginPolicy::List(items)
                }
            }
        };
        let token = match token {
            None => None,
            Some(t) if t.len() >= MIN_TOKEN_BYTES && t.bytes().all(|b| b.is_ascii_graphic()) => {
                Some(t.to_string())
            }
            Some(_) => {
                return Err(format!(
                    "{ENV_TOKEN} must be at least {MIN_TOKEN_BYTES} printable ASCII characters"
                ));
            }
        };
        let rate_per_minute = match rate {
            None => None,
            Some(r) => match r.parse::<u32>() {
                Ok(n) if n >= 1 => Some(n),
                _ => {
                    return Err(format!(
                        "{ENV_RATE_LIMIT} must be a whole number of requests per minute, at least 1"
                    ));
                }
            },
        };
        if public && token.is_none() {
            return Err(format!("{ENV_MODE}=public requires {ENV_TOKEN}"));
        }
        if public && rate_per_minute.is_none() {
            return Err(format!("{ENV_MODE}=public requires {ENV_RATE_LIMIT}"));
        }
        Ok(Self {
            origins,
            token,
            rate_per_minute,
            public,
            execution,
        })
    }

    fn is_default(&self) -> bool {
        self.origins == OriginPolicy::Any
            && self.token.is_none()
            && self.rate_per_minute.is_none()
            && !self.public
            && self.execution
    }

    /// A warning for a deployment that listens beyond loopback without the restrictions A05
    /// requires. It never refuses to start, so the v1 container default keeps working.
    fn exposure_warning(&self, bind: IpAddr) -> Option<String> {
        if bind.is_loopback() || self.public {
            return None;
        }
        let mut gaps = Vec::new();
        if self.token.is_none() {
            gaps.push("no token is required");
        }
        if self.execution {
            gaps.push("execution is enabled");
        }
        if gaps.is_empty() {
            return None;
        }
        Some(format!(
            "warning: listening on {bind}, not loopback: {}. See docs/decisions/service-boundary.md",
            gaps.join(" and ")
        ))
    }

    /// A one-line description for the startup banner. It never includes the token.
    fn summary(&self) -> String {
        let origins = match &self.origins {
            OriginPolicy::Any => "any origin".to_string(),
            OriginPolicy::List(l) => format!("{} listed origin(s) plus same-origin", l.len()),
        };
        let token = if self.token.is_some() {
            "bearer token required"
        } else {
            "no token"
        };
        let rate = self.rate_per_minute.map_or_else(
            || "no rate limit".to_string(),
            |n| format!("{n} requests/min per peer"),
        );
        let mode = if self.public {
            "public mode"
        } else {
            "local mode"
        };
        let execution = if self.execution {
            "execution on"
        } else {
            "execution off"
        };
        format!("{mode}; {execution}; {origins}; {token}; {rate}")
    }

    fn origin_allowed(&self, origin: &str, host: Option<&str>) -> bool {
        match &self.origins {
            OriginPolicy::Any => true,
            OriginPolicy::List(list) => {
                list.iter().any(|o| o.eq_ignore_ascii_case(origin))
                    || host.is_some_and(|h| {
                        origin.eq_ignore_ascii_case(&format!("http://{h}"))
                            || origin.eq_ignore_ascii_case(&format!("https://{h}"))
                    })
            }
        }
    }

    fn cors_for(&self, req: &Request) -> AllowOrigin {
        match &self.origins {
            OriginPolicy::Any => AllowOrigin::Wildcard,
            OriginPolicy::List(_) => match &req.origin {
                Some(o) if self.origin_allowed(o, req.host.as_deref()) => {
                    AllowOrigin::Origin(o.clone())
                }
                _ => AllowOrigin::None,
            },
        }
    }

    fn token_accepts(&self, authorization: Option<&str>) -> bool {
        let Some(expected) = &self.token else {
            return true;
        };
        let presented = authorization
            .and_then(|v| v.split_once(' '))
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
            .map_or("", |(_, t)| t.trim());
        constant_time_eq(presented.as_bytes(), expected.as_bytes())
    }
}

/// Compare without stopping at the first differing byte.
pub(crate) fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff = u8::from(a.len() != b.len());
    for i in 0..a.len().max(b.len()) {
        diff |= a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0);
    }
    diff == 0
}

/// Fixed-window request counter per peer address.
#[derive(Default)]
struct RateLimiter {
    peers: Mutex<HashMap<IpAddr, (Instant, u32)>>,
}

impl RateLimiter {
    /// Count one request. `Err` carries the seconds until the window resets.
    fn check_at(&self, ip: IpAddr, limit: u32, now: Instant) -> Result<(), u64> {
        let Ok(mut peers) = self.peers.lock() else {
            return Err(RATE_WINDOW.as_secs());
        };
        if peers.len() >= MAX_TRACKED_PEERS && !peers.contains_key(&ip) {
            peers.retain(|_, (start, _)| now.duration_since(*start) < RATE_WINDOW);
            if peers.len() >= MAX_TRACKED_PEERS
                && let Some(oldest) = peers.iter().min_by_key(|(_, (s, _))| *s).map(|(k, _)| *k)
            {
                peers.remove(&oldest);
            }
        }
        let entry = peers.entry(ip).or_insert((now, 0));
        if now.duration_since(entry.0) >= RATE_WINDOW {
            *entry = (now, 0);
        }
        if entry.1 >= limit {
            let elapsed = now.duration_since(entry.0);
            return Err(RATE_WINDOW.saturating_sub(elapsed).as_secs().max(1));
        }
        entry.1 += 1;
        Ok(())
    }
}

/// Policy and counters shared by every connection.
#[derive(Default)]
struct Shared {
    policy: AccessPolicy,
    limiter: RateLimiter,
    /// Set by `serve`; unit tests route in process against synthetic sources.
    isolation: Option<Isolation>,
    stats: Stats,
}

/// One parsed HTTP request: the fields routing and access control need.
#[derive(Debug)]
pub(crate) struct Request {
    pub(crate) method: String,
    pub(crate) target: String,
    pub(crate) origin: Option<String>,
    pub(crate) host: Option<String>,
    pub(crate) authorization: Option<String>,
    /// Read by the job provider only.
    pub(crate) last_event_id: Option<String>,
    /// Read by the job provider only.
    pub(crate) idempotency_key: Option<String>,
    pub(crate) body: Vec<u8>,
}

/// Answers connections the worker gate refused. Replying on the accept loop is not an option,
/// because reading the request there would let one idle client stall every accept.
struct Shedder {
    queue: mpsc::SyncSender<TcpStream>,
}

impl Shedder {
    fn start() -> Self {
        let (queue, pending) = mpsc::sync_channel::<TcpStream>(SHED_QUEUE);
        let pending = Arc::new(Mutex::new(pending));
        for _ in 0..SHED_WORKERS {
            let pending = Arc::clone(&pending);
            std::thread::spawn(move || {
                loop {
                    let next = {
                        let Ok(guard) = pending.lock() else { return };
                        guard.recv()
                    };
                    match next {
                        Ok(stream) => shed_response(stream),
                        Err(_) => return,
                    }
                }
            });
        }
        Self { queue }
    }

    /// Queue a refused connection. When the queue is full the connection is dropped.
    fn offer(&self, stream: TcpStream) {
        let _ = self.queue.try_send(stream);
    }
}

/// Send the overload `503` without losing it. Closing a socket that still holds unread request
/// bytes makes the operating system reset the connection, and the peer can then discard the
/// response it was sent. So read the request, reply, stop sending, and drain a bounded amount.
fn shed_response(mut stream: TcpStream) {
    let deadline = Instant::now() + SHED_DEADLINE;
    let _ = stream.set_write_timeout(Some(IO_WRITE_TIMEOUT));
    let mut seen = Vec::new();
    let mut declared_body = None;
    let mut chunk = [0u8; 4096];
    let mut replied = false;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let _ = stream.set_read_timeout(Some(left.max(Duration::from_millis(1))));
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => seen.extend_from_slice(&chunk[..n]),
        }
        if declared_body.is_none()
            && let Some(end) = find_header_end(&seen)
        {
            let head = String::from_utf8_lossy(&seen[..end]).to_ascii_lowercase();
            let length = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse::<usize>().ok())
                .unwrap_or(0);
            declared_body = Some(end + 4 + length.min(SHED_READ_LIMIT));
            replied = HttpResponse::error_json(
                503,
                "Service Unavailable",
                "scanner busy; retry in a moment",
            )
            .write_to(&mut stream)
            .is_ok();
            let _ = stream.shutdown(Shutdown::Write);
        }
        if seen.len() >= SHED_READ_LIMIT || declared_body.is_some_and(|total| seen.len() >= total) {
            break;
        }
    }
    if !replied {
        // No complete request head arrived in time. Reply anyway, then close.
        let _ = HttpResponse::error_json(
            503,
            "Service Unavailable",
            "scanner busy; retry in a moment",
        )
        .write_to(&mut stream);
        let _ = stream.shutdown(Shutdown::Write);
    }
}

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
    let policy = AccessPolicy::from_env().map_err(CliError::Setup)?;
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
    if !policy.is_default() {
        writeln!(out, "access policy: {}", policy.summary())?;
    }
    if let Ok(bound) = listener.local_addr()
        && let Some(warning) = policy.exposure_warning(bound.ip())
    {
        writeln!(out, "{warning}")?;
    }
    out.flush()?;
    let shared = Arc::new(Shared {
        policy,
        limiter: RateLimiter::default(),
        isolation: Some(Isolation::from_env().map_err(CliError::Setup)?),
        stats: Stats::default(),
    });
    serve_loop_with(listener, shared, || Arc::new(HttpRpc::from_env()));
    Ok(crate::EXIT_OK)
}

fn serve_loop_with<F>(listener: TcpListener, shared: Arc<Shared>, make_source: F)
where
    F: Fn() -> Arc<dyn AccountSource + Send + Sync> + Send + Sync,
{
    let gate = Arc::new((Mutex::new(0usize), Condvar::new()));
    let shedder = Shedder::start();
    for incoming in listener.incoming() {
        let Ok(mut stream) = incoming else {
            continue;
        };
        let Some(permit) = WorkerPermit::try_acquire(&gate) else {
            shared.stats.shed.fetch_add(1, Ordering::SeqCst);
            shedder.offer(stream);
            continue;
        };
        let source = make_source();
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || {
            let _permit = permit;
            shared.stats.active.fetch_add(1, Ordering::SeqCst);
            handle_connection_with(&mut stream, source.as_ref(), &shared);
            shared.stats.active.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

#[cfg(test)]
fn handle_connection(stream: &mut TcpStream, source: &dyn AccountSource) {
    handle_connection_with(stream, source, &Shared::default());
}

fn handle_connection_with(stream: &mut TcpStream, source: &dyn AccountSource, shared: &Shared) {
    let _ = stream.set_read_timeout(Some(IO_READ_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_WRITE_TIMEOUT));
    let peer = stream.peer_addr().ok().map(|a| a.ip());
    let resp = match read_request(stream) {
        Ok(Some(req)) => route_with(shared, peer, &req, Instant::now(), || {
            let path = req.target.split('?').next().unwrap_or(&req.target);
            match &shared.isolation {
                Some(isolation) if is_workload(&req.method, path) => {
                    isolation.run(&req.method, &req.target, &req.body, stream, &shared.stats)
                }
                _ => route_request(&req.method, &req.target, &req.body, source),
            }
        }),
        Ok(None) => return,
        Err(ReadErr::TooLarge) => {
            HttpResponse::error_json(413, "Payload Too Large", "request exceeds 1 MiB limit")
        }
        Err(ReadErr::Malformed) => {
            HttpResponse::error_json(400, "Bad Request", "malformed HTTP request")
        }
    };
    shared.stats.answered(resp.status);
    let _ = resp.write_to(stream);
}

#[derive(Debug)]
pub(crate) enum ReadErr {
    TooLarge,
    Malformed,
}

#[cfg(test)]
fn read_http_request(stream: &mut impl Read) -> Result<Option<(String, String, Vec<u8>)>, ReadErr> {
    Ok(read_request(stream)?.map(|r| (r.method, r.target, r.body)))
}

pub(crate) fn read_request(stream: &mut impl Read) -> Result<Option<Request>, ReadErr> {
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
    let (mut origin, mut host, mut authorization) = (None, None, None);
    let (mut last_event_id, mut idempotency_key) = (None, None);
    for line in lines {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let k = k.trim();
        let slot = if k.eq_ignore_ascii_case("content-length") {
            content_len = v.trim().parse().map_err(|_| ReadErr::Malformed)?;
            continue;
        } else if k.eq_ignore_ascii_case("origin") {
            &mut origin
        } else if k.eq_ignore_ascii_case("host") {
            &mut host
        } else if k.eq_ignore_ascii_case("authorization") {
            &mut authorization
        } else if k.eq_ignore_ascii_case("last-event-id") {
            &mut last_event_id
        } else if k.eq_ignore_ascii_case("idempotency-key") {
            &mut idempotency_key
        } else {
            continue;
        };
        // A repeated header that access control reads is ambiguous. Refuse it.
        if slot.is_some() {
            return Err(ReadErr::Malformed);
        }
        *slot = Some(v.trim().to_string());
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
    Ok(Some(Request {
        method,
        target,
        origin,
        host,
        authorization,
        last_event_id,
        idempotency_key,
        body,
    }))
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

/// Route one parsed HTTP request against `source`.
/// Apply the access policy, then route. Order: rate limit, origin, token. Every `/api/*`
/// request is checked, including unknown paths, so a caller learns nothing about routes
/// without passing. `/`, `/index.html`, `/health` and `OPTIONS` need no token.
/// Requests that fetch or execute something, and so run in a worker.
fn is_workload(method: &str, path: &str) -> bool {
    matches!(
        (method, path),
        ("GET", "/api/scan" | "/api/scan.txt") | ("POST", "/api/scan" | "/api/sbf-run")
    )
}

#[cfg(test)]
fn route_with_policy(
    shared: &Shared,
    peer: Option<IpAddr>,
    req: &Request,
    source: &dyn AccountSource,
    now: Instant,
) -> HttpResponse {
    route_with(shared, peer, req, now, || {
        route_request(&req.method, &req.target, &req.body, source)
    })
}

/// Readiness and metrics exist only when a token protects them; the caller has already passed it.
fn operations(shared: &Shared, method: &str, path: &str) -> HttpResponse {
    if shared.policy.token.is_none() {
        return HttpResponse::error_json(404, "Not Found", "unknown endpoint");
    }
    if method != "GET" {
        return HttpResponse::error_json(405, "Method Not Allowed", "unsupported HTTP method");
    }
    let limit = MAX_ACTIVE_WORKERS as u64;
    if path == "/api/metrics" {
        return HttpResponse::json(200, "OK", shared.stats.metrics(limit));
    }
    let worker = shared.isolation.as_ref().is_some_and(Isolation::available);
    match shared.stats.readiness(limit, worker) {
        (true, body) => HttpResponse::json(200, "OK", body),
        (false, body) => HttpResponse::json(503, "Service Unavailable", body),
    }
}

/// Apply the access policy, then answer with `dispatch`.
fn route_with(
    shared: &Shared,
    peer: Option<IpAddr>,
    req: &Request,
    now: Instant,
    dispatch: impl FnOnce() -> HttpResponse,
) -> HttpResponse {
    let policy = &shared.policy;
    let path = req.target.split('?').next().unwrap_or(&req.target);
    let preflight = req.method.eq_ignore_ascii_case("OPTIONS");
    let mut resp = 'routed: {
        if path.starts_with("/api/") {
            if let Some(limit) = policy.rate_per_minute {
                let ip = peer.unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
                if let Err(retry_after) = shared.limiter.check_at(ip, limit, now) {
                    break 'routed HttpResponse::error_json(
                        429,
                        "Too Many Requests",
                        "rate limit exceeded",
                    )
                    .with_header("Retry-After", retry_after.to_string());
                }
            }
            if !preflight {
                if let Some(origin) = &req.origin
                    && !policy.origin_allowed(origin, req.host.as_deref())
                {
                    break 'routed HttpResponse::error_json(403, "Forbidden", "origin not allowed");
                }
                if !policy.token_accepts(req.authorization.as_deref()) {
                    break 'routed HttpResponse::error_json(
                        401,
                        "Unauthorized",
                        "authentication required",
                    )
                    .with_header("WWW-Authenticate", "Bearer");
                }
                if path == "/api/sbf-run" && !policy.execution {
                    break 'routed HttpResponse::error_json(
                        403,
                        "Forbidden",
                        "execution is disabled by deployment policy",
                    );
                }
            }
        }
        if !preflight && matches!(path, "/api/ready" | "/api/metrics") {
            break 'routed operations(shared, &req.method, path);
        }
        dispatch()
    };
    resp.allow_origin = policy.cors_for(req);
    resp
}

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
        ("POST", p) if api_views::is_view_path(p) => handle_view(p, query, body),
        (_, p) if api_views::is_view_path(p) => HttpResponse::error_json(
            405,
            "Method Not Allowed",
            "this view takes POST with the saved document as the body",
        ),
        (_, "/" | "/index.html" | "/health" | "/api/scan" | "/api/scan.txt" | "/api/sbf-run") => {
            HttpResponse::error_json(405, "Method Not Allowed", "unsupported HTTP method")
        }
        _ => HttpResponse::error_json(404, "Not Found", "unknown endpoint"),
    }
}

/// A read-only view of a saved document in the request body. Executes nothing and reads no file.
fn handle_view(path: &str, query: &str, body: &[u8]) -> HttpResponse {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let text = parse_query(query)
        .get("format")
        .is_some_and(|f| f == "text");
    match api_views::view(path, query, body, now) {
        Ok(v) if text => {
            HttpResponse::new(200, "OK", "text/plain; charset=utf-8", "no-store", v.text)
        }
        Ok(v) => HttpResponse::json(200, "OK", v.json),
        Err((404, m)) => HttpResponse::error_json(404, "Not Found", &m),
        Err((_, m)) => HttpResponse::error_json(400, "Bad Request", &m),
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
        assert!(html.contains("<title>TokenScope") && html.contains("/api/scan"));
        assert!(html.contains("Saved evidence"));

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

    // ---- access policy (O13) ----

    const TOKEN: &str = "synthetic-token-0123456789";

    fn request(method: &str, target: &str) -> Request {
        Request {
            method: method.into(),
            target: target.into(),
            origin: None,
            host: None,
            authorization: None,
            last_event_id: None,
            idempotency_key: None,
            body: Vec::new(),
        }
    }

    fn with_origin(mut r: Request, origin: &str) -> Request {
        r.origin = Some(origin.into());
        r
    }

    fn with_auth(mut r: Request, value: &str) -> Request {
        r.authorization = Some(value.into());
        r
    }

    fn shared(origins: Option<&str>, token: Option<&str>, rate: Option<&str>) -> Shared {
        Shared {
            policy: AccessPolicy::from_values(origins, token, rate).unwrap(),
            limiter: RateLimiter::default(),
            isolation: None,
            stats: Stats::default(),
        }
    }

    fn ip(s: &str) -> Option<IpAddr> {
        Some(s.parse().unwrap())
    }

    fn call(shared: &Shared, peer: &str, req: &Request) -> HttpResponse {
        route_with_policy(shared, ip(peer), req, &EmptyRpc, Instant::now())
    }

    fn wire(resp: &HttpResponse) -> String {
        let mut out = Vec::new();
        resp.clone().write_to(&mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    const SCAN: &str = "/api/scan?input=not-an-address";

    #[test]
    fn default_policy_keeps_the_http_v1_response_bytes() {
        let sh = Shared::default();
        let resp = call(
            &sh,
            "127.0.0.1",
            &with_origin(request("GET", "/health"), "https://anywhere.example"),
        );
        let body = std::str::from_utf8(&resp.body).unwrap();
        let expected = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\n\
             Content-Length: {}\r\nCache-Control: no-store\r\n\
             X-Content-Type-Options: nosniff\r\nAccess-Control-Allow-Origin: *\r\n\
             Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
             Access-Control-Allow-Headers: Content-Type\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        assert_eq!(wire(&resp), expected);
        // No token, no origin check and no rate limit by default.
        for _ in 0..200 {
            let r = call(
                &sh,
                "127.0.0.1",
                &with_origin(request("GET", SCAN), "https://x.example"),
            );
            assert_eq!(r.status, 200);
        }
        assert!(AccessPolicy::default().is_default());
    }

    #[test]
    fn policy_values_are_validated_at_startup() {
        for bad in [
            Some("short"),
            Some("has a space in the token value"),
            Some("control\u{7}character-in-token"),
        ] {
            assert!(
                AccessPolicy::from_values(None, bad, None).is_err(),
                "{bad:?}"
            );
        }
        for bad in [
            "app.example",
            "ftp://app.example",
            "https://app.example/path",
            "https://",
            "https://a.example,*",
            ",,",
            "https://app.example, javascript:alert(1)",
        ] {
            assert!(
                AccessPolicy::from_values(Some(bad), None, None).is_err(),
                "{bad}"
            );
        }
        for bad in ["0", "-1", "ten", "1.5", ""] {
            assert!(
                AccessPolicy::from_values(None, None, Some(bad)).is_err(),
                "{bad}"
            );
        }
        let ok = AccessPolicy::from_values(
            Some("HTTPS://App.Example, http://localhost:3000"),
            Some(TOKEN),
            Some("30"),
        )
        .unwrap();
        assert_eq!(
            ok.origins,
            OriginPolicy::List(vec![
                "https://app.example".into(),
                "http://localhost:3000".into()
            ])
        );
        assert_eq!(ok.rate_per_minute, Some(30));
        assert!(
            AccessPolicy::from_values(Some("*"), None, None)
                .unwrap()
                .is_default()
        );
    }

    #[test]
    fn the_token_never_appears_in_debug_or_the_banner_summary() {
        let policy = AccessPolicy::from_values(None, Some(TOKEN), Some("5")).unwrap();
        assert!(!format!("{policy:?}").contains(TOKEN));
        assert!(format!("{policy:?}").contains("<redacted>"));
        assert!(!policy.summary().contains(TOKEN));
        assert!(policy.summary().contains("bearer token required"));
    }

    #[test]
    fn origin_allowlist_denies_unlisted_browsers_and_echoes_listed_ones() {
        let sh = shared(Some("https://app.example"), None, None);

        let listed = call(
            &sh,
            "10.0.0.1",
            &with_origin(request("GET", SCAN), "https://app.example"),
        );
        assert_eq!(listed.status, 200);
        let w = wire(&listed);
        assert!(
            w.contains("Access-Control-Allow-Origin: https://app.example\r\n"),
            "{w}"
        );
        assert!(
            w.contains("Vary: Origin\r\n")
                && w.contains("Allow-Headers: Content-Type, Authorization")
        );
        assert!(!w.contains("Access-Control-Allow-Origin: *"));

        let denied = call(
            &sh,
            "10.0.0.1",
            &with_origin(request("GET", SCAN), "https://evil.example"),
        );
        assert_eq!(denied.status, 403);
        let w = wire(&denied);
        assert!(!w.contains("Access-Control-Allow-Origin"), "{w}");
        let v: serde_json::Value = serde_json::from_slice(&denied.body).unwrap();
        assert_eq!(v["error"], "origin not allowed");

        // The execution route is refused before its body is read.
        let mut run = with_origin(request("POST", "/api/sbf-run"), "https://evil.example");
        run.body = b"not json".to_vec();
        assert_eq!(call(&sh, "10.0.0.1", &run).status, 403);

        // Non-browser clients send no Origin and are not affected.
        let plain = call(&sh, "10.0.0.1", &request("GET", SCAN));
        assert_eq!(plain.status, 200);
        assert!(!wire(&plain).contains("Access-Control-Allow-Origin"));

        // The page's own origin is always allowed.
        let mut same = with_origin(request("GET", SCAN), "http://127.0.0.1:8080");
        same.host = Some("127.0.0.1:8080".into());
        assert_eq!(call(&sh, "10.0.0.1", &same).status, 200);

        // Delivering the page is not an API call, and carries no CORS grant to others.
        let page = call(
            &sh,
            "10.0.0.1",
            &with_origin(request("GET", "/"), "https://evil.example"),
        );
        assert_eq!(page.status, 200);
        assert!(!wire(&page).contains("Access-Control-Allow-Origin"));
    }

    #[test]
    fn preflight_grants_only_listed_origins() {
        let sh = shared(Some("https://app.example"), Some(TOKEN), None);
        let ok = call(
            &sh,
            "10.0.0.1",
            &with_origin(request("OPTIONS", "/api/scan"), "https://app.example"),
        );
        assert_eq!(ok.status, 204);
        assert!(wire(&ok).contains("Access-Control-Allow-Origin: https://app.example"));
        let no = call(
            &sh,
            "10.0.0.1",
            &with_origin(request("OPTIONS", "/api/scan"), "https://evil.example"),
        );
        assert_eq!(no.status, 204);
        assert!(!wire(&no).contains("Access-Control-Allow-Origin"));
    }

    #[test]
    fn bearer_token_gates_every_api_path_and_nothing_else() {
        let sh = shared(None, Some(TOKEN), None);

        let missing = call(&sh, "10.0.0.1", &request("GET", SCAN));
        assert_eq!(missing.status, 401);
        assert!(wire(&missing).contains("WWW-Authenticate: Bearer\r\n"));
        let v: serde_json::Value = serde_json::from_slice(&missing.body).unwrap();
        assert_eq!(v["error"], "authentication required");

        for header in [
            "Bearer wrong-token-0123456789",
            "Bearer synthetic-token-012345678",
            "Bearer synthetic-token-01234567890",
            "Basic synthetic-token-0123456789",
            "synthetic-token-0123456789",
            "Bearer",
            "",
        ] {
            let r = call(&sh, "10.0.0.1", &with_auth(request("GET", SCAN), header));
            assert_eq!(r.status, 401, "{header:?}");
        }

        for scheme in ["Bearer", "bearer", "BEARER"] {
            let header = format!("{scheme} {TOKEN}");
            let r = call(&sh, "10.0.0.1", &with_auth(request("GET", SCAN), &header));
            assert_eq!(r.status, 200, "{header}");
        }

        // Unknown API paths and the execution route are denied before routing.
        assert_eq!(
            call(&sh, "10.0.0.1", &request("GET", "/api/nope")).status,
            401
        );
        assert_eq!(
            call(&sh, "10.0.0.1", &request("POST", "/api/sbf-run")).status,
            401
        );
        let bearer = format!("Bearer {TOKEN}");
        assert_eq!(
            call(
                &sh,
                "10.0.0.1",
                &with_auth(request("GET", "/api/nope"), &bearer)
            )
            .status,
            404
        );

        // Liveness, the page and preflight need no token.
        for (m, t) in [
            ("GET", "/health"),
            ("GET", "/"),
            ("GET", "/index.html"),
            ("OPTIONS", "/api/scan"),
        ] {
            let want = if m == "OPTIONS" { 204 } else { 200 };
            assert_eq!(
                call(&sh, "10.0.0.1", &request(m, t)).status,
                want,
                "{m} {t}"
            );
        }
    }

    #[test]
    fn token_comparison_checks_length_and_content() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"abcd"));
        assert!(!constant_time_eq(b"abcd", b"abc"));
        assert!(!constant_time_eq(b"", b"a"));
        assert!(constant_time_eq(b"", b""));
    }

    #[test]
    fn rate_limit_is_per_peer_per_window_and_counts_denied_requests() {
        let sh = shared(None, None, Some("2"));
        let t0 = Instant::now();
        let hit = |peer: &str, at: Instant, target: &str| {
            route_with_policy(&sh, ip(peer), &request("GET", target), &EmptyRpc, at)
        };
        assert_eq!(hit("10.0.0.1", t0, SCAN).status, 200);
        assert_eq!(hit("10.0.0.1", t0, SCAN).status, 200);
        let limited = hit("10.0.0.1", t0 + Duration::from_secs(10), SCAN);
        assert_eq!(limited.status, 429);
        let retry = limited
            .extra_headers
            .iter()
            .find(|(k, _)| *k == "Retry-After")
            .map(|(_, v)| v.parse::<u64>().unwrap())
            .unwrap();
        assert!((1..=60).contains(&retry) && retry == 50, "{retry}");
        assert!(wire(&limited).contains("Retry-After: 50\r\n"));

        // Another peer has its own budget. The page and liveness are not counted.
        assert_eq!(hit("10.0.0.2", t0, SCAN).status, 200);
        for _ in 0..5 {
            assert_eq!(hit("10.0.0.1", t0, "/health").status, 200);
            assert_eq!(hit("10.0.0.1", t0, "/").status, 200);
        }

        // The window resets.
        assert_eq!(
            hit("10.0.0.1", t0 + Duration::from_secs(61), SCAN).status,
            200
        );

        // Failed authentication still spends the budget, which slows guessing.
        let sh = shared(None, Some(TOKEN), Some("2"));
        let bad = |at: Instant| {
            route_with_policy(
                &sh,
                ip("10.0.0.9"),
                &with_auth(request("GET", SCAN), "Bearer nope-nope-nope-nope"),
                &EmptyRpc,
                at,
            )
        };
        assert_eq!(bad(t0).status, 401);
        assert_eq!(bad(t0).status, 401);
        assert_eq!(bad(t0).status, 429);
    }

    #[test]
    fn rate_limiter_memory_is_bounded() {
        let limiter = RateLimiter::default();
        let now = Instant::now();
        for n in 0..(MAX_TRACKED_PEERS as u32 + 50) {
            limiter
                .check_at(IpAddr::V4(Ipv4Addr::from(n)), 5, now)
                .unwrap();
        }
        assert!(limiter.peers.lock().unwrap().len() <= MAX_TRACKED_PEERS);
    }

    #[test]
    fn request_headers_are_parsed_and_ambiguous_ones_rejected() {
        let raw = b"GET /api/scan?input=x HTTP/1.1\r\nhOsT: 127.0.0.1:8080\r\nORIGIN: https://app.example\r\nauthorization: Bearer abc\r\n\r\n";
        let req = read_request(&mut Cursor::new(&raw[..])).unwrap().unwrap();
        assert_eq!(req.host.as_deref(), Some("127.0.0.1:8080"));
        assert_eq!(req.origin.as_deref(), Some("https://app.example"));
        assert_eq!(req.authorization.as_deref(), Some("Bearer abc"));

        for dup in [
            "Authorization: a\r\nAuthorization: b",
            "Origin: x\r\nOrigin: y",
            "Host: a\r\nHost: b",
        ] {
            let raw = format!("GET / HTTP/1.1\r\n{dup}\r\n\r\n");
            assert!(
                matches!(
                    read_request(&mut Cursor::new(raw.as_bytes())),
                    Err(ReadErr::Malformed)
                ),
                "{dup}"
            );
        }
    }

    #[test]
    fn policy_is_enforced_over_a_real_loopback_connection() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let sh = Arc::new(shared(None, Some(TOKEN), Some("3")));
        let server_state = Arc::clone(&sh);
        std::thread::spawn(move || {
            for _ in 0..4 {
                if let Ok((mut stream, _)) = listener.accept() {
                    handle_connection_with(&mut stream, &EmptyRpc, &server_state);
                }
            }
        });
        let ask = |head: &str| {
            let mut conn = TcpStream::connect(addr).unwrap();
            conn.write_all(
                format!(
                    "GET /api/scan?input=not-an-address HTTP/1.1\r\nHost: localhost\r\n{head}\r\n"
                )
                .as_bytes(),
            )
            .unwrap();
            let mut resp = String::new();
            conn.read_to_string(&mut resp).unwrap();
            resp
        };
        assert!(ask("").starts_with("HTTP/1.1 401 Unauthorized"));
        let auth = format!("Authorization: Bearer {TOKEN}\r\n");
        assert!(ask(&auth).starts_with("HTTP/1.1 200 OK"));
        // The third request in the window is still counted, and the fourth is refused.
        assert!(ask("").starts_with("HTTP/1.1 401 Unauthorized"));
        assert!(ask("").starts_with("HTTP/1.1 429 Too Many Requests"));
    }

    // ---- deployment mode and execution switch (M03) ----

    fn settings(
        mode: Option<&str>,
        execution: Option<&str>,
        token: Option<&str>,
        rate: Option<&str>,
        origins: Option<&str>,
    ) -> Result<AccessPolicy, String> {
        AccessPolicy::from_settings(&Settings {
            origins,
            token,
            rate,
            mode,
            execution,
        })
    }

    fn shared_with(policy: AccessPolicy) -> Shared {
        Shared {
            policy,
            limiter: RateLimiter::default(),
            isolation: None,
            stats: Stats::default(),
        }
    }

    const CONTAINER_CHECK_BODY: &[u8] = br#"{"config":{"target_id":"x","elf_path":"/etc/passwd"}}"#;

    #[test]
    fn local_defaults_preserve_the_http_v1_execution_route_behavior() {
        let policy = AccessPolicy::default();
        assert!(policy.is_default() && policy.execution && !policy.public);
        assert!(settings(None, None, None, None, None).unwrap().is_default());
        assert!(
            settings(Some("LOCAL"), Some("ON"), None, None, None)
                .unwrap()
                .is_default()
        );

        // The shapes the container check relies on stay `400` with an error body.
        let sh = Shared::default();
        let mut post = request("POST", "/api/sbf-run");
        post.body = CONTAINER_CHECK_BODY.to_vec();
        let resp = call(&sh, "127.0.0.1", &post);
        assert_eq!(resp.status, 400);
        assert!(
            serde_json::from_slice::<serde_json::Value>(&resp.body).unwrap()["error"].is_string()
        );
        assert_eq!(
            call(&sh, "127.0.0.1", &request("POST", "/health")).status,
            405
        );
        assert_eq!(
            call(&sh, "127.0.0.1", &request("GET", "/missing")).status,
            404
        );
    }

    #[test]
    fn mode_and_execution_values_are_validated_at_startup() {
        for (mode, exec) in [
            (Some("hosted"), None),
            (Some(""), None),
            (None, Some("maybe")),
            (None, Some("1")),
            (None, Some("")),
        ] {
            // An empty value counts as unset in the environment, so these are direct values.
            assert!(
                settings(mode, exec, None, None, None).is_err(),
                "{mode:?} {exec:?}"
            );
        }
        let off = settings(None, Some("off"), None, None, None).unwrap();
        assert!(!off.execution && !off.public && !off.is_default());

        let token = Some(TOKEN);
        let rate = Some("10");
        let ok = settings(Some("PUBLIC"), None, token, rate, None).unwrap();
        assert!(ok.public && !ok.execution);
        assert!(ok.summary().contains("public mode") && ok.summary().contains("execution off"));
        assert!(!ok.summary().contains(TOKEN));

        let hosted = settings(Some("public"), Some("on"), token, rate, None).unwrap_err();
        assert!(
            hosted.contains("hosted execution is not enabled"),
            "{hosted}"
        );
        assert!(
            settings(Some("public"), None, None, rate, None)
                .unwrap_err()
                .contains("requires TOKENSCOPE_SERVE_TOKEN")
        );
        assert!(
            settings(Some("public"), None, token, None, None)
                .unwrap_err()
                .contains("requires TOKENSCOPE_SERVE_RATE_LIMIT")
        );
        for wildcard in ["*", "https://a.example, *"] {
            assert!(
                settings(Some("public"), None, token, rate, Some(wildcard)).is_err(),
                "{wildcard}"
            );
        }
        assert!(
            settings(
                Some("public"),
                None,
                token,
                rate,
                Some("https://app.example")
            )
            .is_ok()
        );
    }

    #[test]
    fn disabled_execution_denies_the_route_before_parsing_and_leaves_others_alone() {
        let sh = shared_with(settings(None, Some("off"), None, None, None).unwrap());
        for (method, body) in [
            ("POST", &b"not json"[..]),
            ("POST", CONTAINER_CHECK_BODY),
            ("POST", b""),
            ("GET", b""),
        ] {
            let mut req = request(method, "/api/sbf-run");
            req.body = body.to_vec();
            let resp = call(&sh, "10.0.0.1", &req);
            assert_eq!(resp.status, 403, "{method}");
            let v: serde_json::Value = serde_json::from_slice(&resp.body).unwrap();
            assert_eq!(v["error"], "execution is disabled by deployment policy");
        }
        assert_eq!(call(&sh, "10.0.0.1", &request("GET", SCAN)).status, 200);
        assert_eq!(
            call(&sh, "10.0.0.1", &request("GET", "/health")).status,
            200
        );
        assert_eq!(call(&sh, "10.0.0.1", &request("GET", "/")).status, 200);
        assert_eq!(
            call(&sh, "10.0.0.1", &request("OPTIONS", "/api/sbf-run")).status,
            204
        );
    }

    #[test]
    fn public_mode_denies_execution_origins_and_anonymous_callers() {
        let sh =
            shared_with(settings(Some("public"), None, Some(TOKEN), Some("100"), None).unwrap());
        let bearer = format!("Bearer {TOKEN}");
        let mut run = request("POST", "/api/sbf-run");
        run.body = CONTAINER_CHECK_BODY.to_vec();

        // Authentication comes first, so an anonymous caller learns nothing about the route.
        assert_eq!(call(&sh, "10.0.0.1", &run).status, 401);
        let authed = with_auth(run, &bearer);
        assert_eq!(call(&sh, "10.0.0.1", &authed).status, 403);

        // Browsers: same-origin only. Others are denied, and none gets a wildcard.
        let evil = with_auth(
            with_origin(request("GET", SCAN), "https://evil.example"),
            &bearer,
        );
        assert_eq!(call(&sh, "10.0.0.1", &evil).status, 403);
        let mut same = with_auth(
            with_origin(request("GET", SCAN), "https://scan.example"),
            &bearer,
        );
        same.host = Some("scan.example".into());
        let resp = call(&sh, "10.0.0.1", &same);
        assert_eq!(resp.status, 200);
        assert!(!wire(&resp).contains("Access-Control-Allow-Origin: *"));
        let page = call(&sh, "10.0.0.1", &request("GET", "/"));
        assert_eq!(page.status, 200);
        assert!(!wire(&page).contains("Access-Control-Allow-Origin: *"));
        let health = call(&sh, "10.0.0.1", &request("GET", "/health"));
        assert!(!wire(&health).contains("Access-Control-Allow-Origin: *"));
    }

    #[test]
    fn exposure_warning_names_each_missing_restriction() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        let default = AccessPolicy::default();
        assert!(default.exposure_warning(ip("127.0.0.1")).is_none());
        assert!(default.exposure_warning(ip("::1")).is_none());
        let both = default.exposure_warning(ip("0.0.0.0")).unwrap();
        assert!(
            both.contains("no token is required") && both.contains("execution is enabled"),
            "{both}"
        );
        assert!(default.exposure_warning(ip("::")).is_some());

        let tokened = settings(None, None, Some(TOKEN), None, None).unwrap();
        let only_exec = tokened.exposure_warning(ip("10.1.2.3")).unwrap();
        assert!(
            only_exec.contains("execution is enabled") && !only_exec.contains("no token"),
            "{only_exec}"
        );
        let no_exec = settings(None, Some("off"), None, None, None).unwrap();
        let only_token = no_exec.exposure_warning(ip("10.1.2.3")).unwrap();
        assert!(
            only_token.contains("no token is required")
                && !only_token.contains("execution is enabled")
        );
        let closed = settings(None, Some("off"), Some(TOKEN), None, None).unwrap();
        assert!(closed.exposure_warning(ip("10.1.2.3")).is_none());
        let public = settings(Some("public"), None, Some(TOKEN), Some("5"), None).unwrap();
        assert!(public.exposure_warning(ip("0.0.0.0")).is_none());
        assert!(!both.contains(TOKEN));
    }

    // ---- overload response framing ----

    use std::sync::atomic::AtomicUsize;

    /// An account source that blocks inside the RPC call until released, so a test can hold every
    /// worker busy.
    struct HeldRpc {
        entered: Arc<AtomicUsize>,
        release: Arc<(Mutex<bool>, Condvar)>,
    }

    impl AccountSource for HeldRpc {
        fn get_account(
            &self,
            _cluster: Cluster,
            _address: &str,
        ) -> Result<Option<RpcAccount>, RpcError> {
            self.entered.fetch_add(1, Ordering::SeqCst);
            let (lock, wake) = &*self.release;
            let mut open = lock.lock().unwrap();
            while !*open {
                open = wake.wait(open).unwrap();
            }
            Ok(None)
        }
    }

    #[test]
    fn a_shed_overload_response_arrives_whole_even_when_the_request_has_a_body() {
        let entered = Arc::new(AtomicUsize::new(0));
        let release = Arc::new((Mutex::new(false), Condvar::new()));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (held_by, release_by) = (Arc::clone(&entered), Arc::clone(&release));
        std::thread::spawn(move || {
            serve_loop_with(listener, Arc::new(Shared::default()), move || {
                Arc::new(HeldRpc {
                    entered: Arc::clone(&held_by),
                    release: Arc::clone(&release_by),
                })
            });
        });

        // Hold every worker inside the RPC call.
        let mut held = Vec::new();
        for _ in 0..MAX_ACTIVE_WORKERS {
            let mut conn = TcpStream::connect(addr).unwrap();
            conn.write_all(
                b"GET /api/scan?input=11111111111111111111111111111111&cluster=devnet HTTP/1.1\r\nHost: x\r\n\r\n",
            )
            .unwrap();
            held.push(conn);
        }
        let start = Instant::now();
        while entered.load(Ordering::SeqCst) < MAX_ACTIVE_WORKERS {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "workers never became busy"
            );
            std::thread::sleep(Duration::from_millis(5));
        }

        // Every further request is shed. Its response must still arrive in full.
        let body = vec![b'x'; 4096];
        for attempt in 0..20 {
            let mut conn = TcpStream::connect(addr).unwrap();
            conn.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let head = format!(
                "POST /api/scan HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n",
                body.len()
            );
            // The server may already have answered, so a write error is not a failure.
            let _ = conn.write_all(head.as_bytes());
            let _ = conn.write_all(&body);
            let mut bytes = Vec::new();
            conn.read_to_end(&mut bytes).unwrap_or_else(|e| {
                panic!("attempt {attempt}: connection reset before the response arrived: {e}")
            });
            let split = bytes
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
                .unwrap_or_else(|| panic!("attempt {attempt}: no complete response head"));
            let text = std::str::from_utf8(&bytes[..split]).unwrap();
            assert!(
                text.starts_with("HTTP/1.1 503 Service Unavailable"),
                "attempt {attempt}: {text}"
            );
            let declared: usize = text
                .lines()
                .find_map(|l| l.strip_prefix("Content-Length: "))
                .unwrap()
                .parse()
                .unwrap();
            let payload = &bytes[split + 4..];
            assert_eq!(
                payload.len(),
                declared,
                "attempt {attempt}: the body is missing or truncated"
            );
            let v: serde_json::Value = serde_json::from_slice(payload).unwrap();
            assert_eq!(v["error"], "scanner busy; retry in a moment");
        }

        let (lock, wake) = &*release;
        *lock.lock().unwrap() = true;
        wake.notify_all();
        drop(held);
    }

    #[test]
    fn idle_shed_connections_get_a_bounded_reply_and_never_stall_the_accept_loop() {
        let entered = Arc::new(AtomicUsize::new(0));
        let release = Arc::new((Mutex::new(false), Condvar::new()));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (held_by, release_by) = (Arc::clone(&entered), Arc::clone(&release));
        std::thread::spawn(move || {
            serve_loop_with(listener, Arc::new(Shared::default()), move || {
                Arc::new(HeldRpc {
                    entered: Arc::clone(&held_by),
                    release: Arc::clone(&release_by),
                })
            });
        });
        let mut held = Vec::new();
        for _ in 0..MAX_ACTIVE_WORKERS {
            let mut conn = TcpStream::connect(addr).unwrap();
            conn.write_all(
                b"GET /api/scan?input=11111111111111111111111111111111&cluster=devnet HTTP/1.1\r\nHost: x\r\n\r\n",
            )
            .unwrap();
            held.push(conn);
        }
        let start = Instant::now();
        while entered.load(Ordering::SeqCst) < MAX_ACTIVE_WORKERS {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "workers never became busy"
            );
            std::thread::sleep(Duration::from_millis(5));
        }

        // Clients that connect and send nothing. They must not block the accept loop.
        let idle: Vec<_> = (0..6).map(|_| TcpStream::connect(addr).unwrap()).collect();

        // The accept loop is free: a new connection is still taken and answered promptly.
        let mut probe = TcpStream::connect(addr).unwrap();
        probe
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        probe
            .write_all(b"GET /health HTTP/1.1\r\nHost: x\r\n\r\n")
            .unwrap();
        let begun = Instant::now();
        let mut reply = String::new();
        probe.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 503"), "{reply}");
        assert!(
            begun.elapsed() < Duration::from_secs(3),
            "the reply was not bounded"
        );

        // Each idle client still gets a whole reply after the deadline, then a clean close.
        for mut conn in idle {
            conn.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut bytes = String::new();
            conn.read_to_string(&mut bytes).unwrap();
            assert!(
                bytes.starts_with("HTTP/1.1 503") && bytes.contains("scanner busy"),
                "{bytes}"
            );
        }

        // Once workers are free, normal service resumes.
        let (lock, wake) = &*release;
        *lock.lock().unwrap() = true;
        wake.notify_all();
        drop(held);
        let resumed = (0..40).any(|_| {
            std::thread::sleep(Duration::from_millis(50));
            let mut conn = TcpStream::connect(addr).unwrap();
            conn.write_all(b"GET /health HTTP/1.1\r\nHost: x\r\n\r\n")
                .unwrap();
            let mut text = String::new();
            conn.read_to_string(&mut text).unwrap();
            text.starts_with("HTTP/1.1 200")
        });
        assert!(
            resumed,
            "service did not resume after the workers were released"
        );
    }
}
