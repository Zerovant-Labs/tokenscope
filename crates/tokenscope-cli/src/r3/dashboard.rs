//! `tokenscope jobs`: the loopback OPS-1 provider and its command-line and terminal clients (R3 M03).
//!
//! `jobs serve` runs the [`Coordinator`] and is the only listener. It binds `127.0.0.1` and is
//! separate from `tokenscope serve`, which can listen on a public address. Every other command is a
//! client of it. Records go to standard output as JSON; progress goes to standard error.

use std::{
    fs::File,
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::{Value, json};
use tokenscope_tui::r3::dashboard as tui;

use super::{
    jobs::{Config, Coordinator, Next, Producer, Subscription, store_input},
    operation::{
        Access, Budget, Capabilities, Control, ControlOutcome, ControlRequest, Decimal, Envelope,
        ErrorBody, ErrorCode, EventType, HEARTBEAT, JobKind, JobList, MAX_EVENT_BYTES,
        OperationRequest, Profile, RETRY_SECONDS, Record, Rejection, Route, SCHEMA, SCHEMA_VERSION,
        SESSION_IDLE, STALE_AFTER, Session, Snapshot, State, is_id, parse, parse_body, reject,
    },
};
use crate::{
    EXIT_OK, EXIT_VIOLATIONS,
    commands::CliError,
    serve::{INDEX_HTML, ReadErr, Request, constant_time_eq, read_request},
};

/// The one project of a workspace served here.
const PROJECT: &str = "local";
/// Holds the server address for client commands.
const URL_ENV: &str = "TOKENSCOPE_JOBS_URL";
/// Holds the access token for client commands. Not a flag: other users can read arguments.
const TOKEN_ENV: &str = "TOKENSCOPE_JOBS_TOKEN";
/// Open connections, event streams included.
const MAX_CONNECTIONS: usize = 32;
const MAX_RESPONSE_BYTES: u64 = 8 * 1024 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(10);
/// The job was refused or failed because this release cannot run it.
const EXIT_UNSUPPORTED: i32 = 4;
/// The job was cancelled, interrupted or paused.
const EXIT_STOPPED: i32 = 6;

/// Where the server is.
#[derive(Debug, Args)]
pub struct Server {
    /// Server address as `jobs serve` printed it (default: `TOKENSCOPE_JOBS_URL`). The token is read
    /// from `TOKENSCOPE_JOBS_TOKEN`.
    #[arg(long)]
    url: Option<String>,
}

/// How progress is shown on standard error.
#[derive(Debug, Args, Clone, Copy)]
pub struct Progress {
    /// Show no progress.
    #[arg(long)]
    quiet: bool,
    /// Show progress as one OPS-1 event per line.
    #[arg(long, conflicts_with = "quiet")]
    progress_json: bool,
}

/// `tokenscope jobs` subcommands.
#[derive(Debug, Subcommand)]
pub enum JobsCommand {
    /// Run the job server on the loopback address until it is stopped. It prints its address and
    /// access token.
    Serve {
        /// Workspace directory. Created private to you.
        #[arg(long)]
        dir: PathBuf,
        /// Port on 127.0.0.1 (0 picks a free one).
        #[arg(long, default_value_t = 0)]
        port: u16,
        /// Built demo programs (default: the engine's program directory).
        #[arg(long)]
        programs: Option<PathBuf>,
        /// Let clients start and resume jobs. Without it they can only read, cancel and checkpoint.
        #[arg(long)]
        allow_execution: bool,
    },
    /// Start a built-in escrow campaign.
    Start {
        /// Server to call.
        #[command(flatten)]
        server: Server,
        /// The server's workspace directory, to store the input in.
        #[arg(long)]
        dir: PathBuf,
        /// `demo-escrow-vulnerable` or `demo-escrow-corrected`.
        #[arg(long)]
        target: String,
        /// Scenario suite, as for `run --suite`.
        #[arg(long, default_value = "core")]
        suite: String,
        /// Seed of the generated cases.
        #[arg(long, default_value_t = 7)]
        seed: u64,
        /// Number of generated cases.
        #[arg(long, default_value_t = 0)]
        generated: u64,
        /// Case workers, 1 to 4.
        #[arg(long, default_value_t = 1)]
        workers: u64,
        /// Active time limit in seconds.
        #[arg(long, default_value_t = 3600)]
        max_seconds: u64,
        /// Idempotency key: the same key and request give the same job (default: a new one).
        #[arg(long)]
        key: Option<String>,
        /// Follow the job until it stops, and exit with its outcome.
        #[arg(long)]
        follow: bool,
        /// Progress output.
        #[command(flatten)]
        progress: Progress,
    },
    /// Show what the server can run.
    Capabilities {
        /// Server to call.
        #[command(flatten)]
        server: Server,
    },
    /// List jobs, newest first.
    List {
        /// Server to call.
        #[command(flatten)]
        server: Server,
        /// `next_cursor` of the previous page.
        #[arg(long)]
        cursor: Option<String>,
    },
    /// Show one job.
    Show {
        /// Server to call.
        #[command(flatten)]
        server: Server,
        /// Job identifier.
        id: String,
    },
    /// Follow a job until it ends, pauses or is interrupted, and exit with its outcome.
    Follow {
        /// Server to call.
        #[command(flatten)]
        server: Server,
        /// Job identifier.
        id: String,
        /// Progress output.
        #[command(flatten)]
        progress: Progress,
    },
    /// Cancel a job.
    Cancel {
        /// Server to call.
        #[command(flatten)]
        server: Server,
        /// Job identifier.
        id: String,
    },
    /// Save a checkpoint of a running campaign.
    Checkpoint {
        /// Server to call.
        #[command(flatten)]
        server: Server,
        /// Job identifier.
        id: String,
        /// Pause once the checkpoint is saved.
        #[arg(long)]
        pause: bool,
    },
    /// Resume a paused or interrupted campaign from its checkpoint.
    Resume {
        /// Server to call.
        #[command(flatten)]
        server: Server,
        /// Job identifier.
        id: String,
    },
    /// Watch and control jobs in the terminal.
    Ui {
        /// Server to call.
        #[command(flatten)]
        server: Server,
    },
}

pub(crate) fn run(command: JobsCommand, out: &mut dyn Write) -> Result<i32, CliError> {
    match execute(command, out) {
        Ok(code) => Ok(code),
        Err(Fail::Local(error)) => Err(error),
        Err(Fail::Refused(body)) => {
            let text = format!("{} ({})", body.message, code_name(body.code));
            match body.code {
                ErrorCode::Unsupported => {
                    eprintln!("error: {text}");
                    Ok(EXIT_UNSUPPORTED)
                }
                ErrorCode::Invalid => Err(CliError::Usage(text)),
                _ => Err(CliError::Setup(text)),
            }
        }
        Err(Fail::Unreachable(why)) => Err(CliError::Setup(why)),
    }
}

fn execute(command: JobsCommand, out: &mut dyn Write) -> Result<i32, Fail> {
    match command {
        JobsCommand::Serve {
            dir,
            port,
            programs,
            allow_execution,
        } => serve(&dir, port, programs, allow_execution, out)?,
        JobsCommand::Capabilities { server } => {
            let client = Client::connect(&server)?;
            let capabilities: Capabilities = client.call("GET", "capabilities", &[], b"")?;
            print(out, &capabilities)?;
        }
        JobsCommand::Start {
            server,
            dir,
            target,
            suite,
            seed,
            generated,
            workers,
            max_seconds,
            key,
            follow,
            progress,
        } => {
            let client = Client::connect(&server)?;
            let key = match key {
                Some(key) => checked(key)?,
                None => new_secret()?,
            };
            let input = json!({"schema": "tokenscope.campaign-input.v1", "suite": suite,
                "seed": seed.to_string(), "generated": generated, "workers": workers});
            let request = OperationRequest {
                schema: SCHEMA.into(),
                schema_version: SCHEMA_VERSION,
                project_id: PROJECT.into(),
                target_id: checked(target)?,
                kind: JobKind::Campaign,
                input: store_input(&dir, PROJECT, input.to_string().as_bytes())?,
                profile: Profile {
                    name: "escrow".into(),
                    version: "1".into(),
                },
                backend: "mollusk".into(),
                budget: Budget {
                    max_elapsed_ms: Decimal(max_seconds.saturating_mul(1000)),
                    max_cases: None,
                    max_memory_bytes: None,
                },
            };
            let body = serde_json::to_vec(&request).map_err(std::io::Error::from)?;
            let snapshot: Snapshot =
                client.call("POST", "jobs", &[("Idempotency-Key", &key)], &body)?;
            if follow {
                return finish(&client, &snapshot.latest.job_id, progress, out);
            }
            print(out, &snapshot)?;
        }
        JobsCommand::List { server, cursor } => {
            let client = Client::connect(&server)?;
            let path = match cursor {
                Some(cursor) => format!("jobs?cursor={}", checked(cursor)?),
                None => "jobs".into(),
            };
            let list: JobList = client.call("GET", &path, &[], b"")?;
            print(out, &list)?;
        }
        JobsCommand::Show { server, id } => {
            print(out, &Client::connect(&server)?.snapshot(&checked(id)?)?)?;
        }
        JobsCommand::Follow {
            server,
            id,
            progress,
        } => return finish(&Client::connect(&server)?, &checked(id)?, progress, out),
        JobsCommand::Cancel { server, id } => {
            control(&server, id, Control::Cancel, false, out)?;
        }
        JobsCommand::Checkpoint { server, id, pause } => {
            control(&server, id, Control::Checkpoint, pause, out)?;
        }
        JobsCommand::Resume { server, id } => {
            control(&server, id, Control::Resume, false, out)?;
        }
        JobsCommand::Ui { server } => {
            let mut client = Client::connect(&server)?;
            if !std::io::IsTerminal::is_terminal(&std::io::stdout()) {
                return Err(CliError::Usage("`jobs ui` needs a terminal".into()).into());
            }
            tui::run(&mut client)?;
        }
    }
    Ok(EXIT_OK)
}

fn print(out: &mut dyn Write, record: &impl Serialize) -> std::io::Result<()> {
    serde_json::to_writer_pretty(&mut *out, record)?;
    writeln!(out)
}

/// An identifier that is safe to put in a request line or header.
fn checked(id: String) -> Result<String, Fail> {
    if is_id(&id) {
        Ok(id)
    } else {
        Err(CliError::Usage("not a valid identifier".into()).into())
    }
}

fn code_name(code: ErrorCode) -> String {
    serde_json::to_value(code)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// 32 random bytes in hex: access tokens and idempotency keys.
fn new_secret() -> std::io::Result<String> {
    let mut bytes = [0u8; 32];
    // shortcut: Unix only; use the platform random source when another build needs jobs.
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

// The provider.

struct Token {
    value: String,
    used: Instant,
    /// Changes with the value, so that streams of a revoked session end.
    generation: u64,
}

impl Token {
    fn new(now: Instant) -> std::io::Result<Self> {
        Ok(Self {
            value: new_secret()?,
            used: now,
            generation: 0,
        })
    }

    /// Admits one request. An expired session is replaced and the new token returned, for the
    /// terminal of the server only.
    fn admit(
        &mut self,
        access: &Access<'_>,
        route: Route<'_>,
        request: &Request,
        now: Instant,
    ) -> (Result<u64, Rejection>, Option<String>) {
        let known = request
            .authorization
            .as_deref()
            .and_then(|a| a.strip_prefix("Bearer "))
            .is_some_and(|t| constant_time_eq(t.as_bytes(), self.value.as_bytes()));
        let idle = now.saturating_duration_since(self.used);
        let session = known.then_some(Session {
            project_id: PROJECT,
            idle,
        });
        let verdict = access.admit(
            route,
            request.host.as_deref(),
            request.origin.as_deref(),
            session,
        );
        let mut replaced = None;
        match &verdict {
            Ok(()) => self.used = now,
            Err(r) if r.code == ErrorCode::Expired && known && idle >= SESSION_IDLE => {
                if let Ok(value) = new_secret() {
                    self.value = value.clone();
                    self.used = now;
                    self.generation += 1;
                    replaced = Some(value);
                }
            }
            Err(_) => {}
        }
        (verdict.map(|()| self.generation), replaced)
    }
}

struct Shared {
    jobs: Coordinator,
    host: String,
    origin: String,
    execution: bool,
    token: Mutex<Token>,
    open: AtomicUsize,
    refused: AtomicU64,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn serve(
    dir: &Path,
    port: u16,
    programs: Option<PathBuf>,
    execution: bool,
    out: &mut dyn Write,
) -> Result<(), Fail> {
    let programs = programs.unwrap_or_else(tokenscope_adapter::default_program_dir);
    let producer = Producer::campaign(&std::env::current_exe()?, &programs)?;
    let mut config = Config::new(dir, vec![producer]);
    config.execution = execution;
    let jobs = Coordinator::open(config).map_err(|e| {
        CliError::Setup(format!(
            "cannot open the workspace `{}`: {e}",
            dir.display()
        ))
    })?;
    for id in jobs.unreadable() {
        eprintln!("warning: job {id} has a damaged journal and is left untouched");
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .map_err(|e| CliError::Setup(format!("cannot bind 127.0.0.1:{port}: {e}")))?;
    let host = listener.local_addr()?.to_string();
    let origin = format!("http://{host}");
    let token = Token::new(Instant::now())?;
    if !execution {
        eprintln!("execution is off: start with --allow-execution to run jobs");
    }
    writeln!(out, "TokenScope jobs: {origin}")?;
    writeln!(out, "access token: {}", token.value)?;
    out.flush()?;
    let shared = Arc::new(Shared {
        jobs,
        host,
        origin,
        execution,
        token: Mutex::new(token),
        open: AtomicUsize::new(0),
        refused: AtomicU64::new(0),
    });
    for mut stream in listener.incoming().flatten() {
        let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
        let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
        if shared.open.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
            shared.open.fetch_sub(1, Ordering::SeqCst);
            // shortcut: the unread request can reset the connection before the client reads this.
            shared.refuse(&mut stream, &reject(ErrorCode::Unavailable, "server busy"));
            continue;
        }
        let shared = Arc::clone(&shared);
        thread::spawn(move || {
            shared.handle(&mut stream);
            let _ = stream.shutdown(Shutdown::Write);
            shared.open.fetch_sub(1, Ordering::SeqCst);
        });
    }
    Ok(())
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status} OPS\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    );
    // A client that left has nothing to be told.
    let _ = stream
        .write_all(head.as_bytes())
        .and_then(|()| stream.write_all(body));
}

fn record(status: u16, value: &impl Serialize) -> Result<(u16, Vec<u8>), Rejection> {
    serde_json::to_vec(value)
        .map(|body| (status, body))
        .map_err(|_| reject(ErrorCode::Unavailable, "the record cannot be written"))
}

impl Shared {
    fn refuse(&self, stream: &mut TcpStream, rejection: &Rejection) {
        let id = format!("r{}", self.refused.fetch_add(1, Ordering::SeqCst) + 1);
        let body = serde_json::to_vec(&ErrorBody::new(rejection, &id)).unwrap_or_default();
        respond(stream, rejection.code.status(), "application/json", &body);
    }

    fn handle(&self, stream: &mut TcpStream) {
        let request = match read_request(stream) {
            Ok(Some(request)) => request,
            Ok(None) => return,
            Err(ReadErr::TooLarge) => {
                let r = reject(ErrorCode::TooLarge, "request is over 1 MiB");
                return self.refuse(stream, &r);
            }
            Err(ReadErr::Malformed) => {
                let r = reject(ErrorCode::Invalid, "malformed HTTP request");
                return self.refuse(stream, &r);
            }
        };
        // The page holds no credential, so it needs no token, but the host is still checked.
        if request.method == "GET"
            && matches!(request.target.as_str(), "/" | "/index.html")
            && request.host.as_deref() == Some(&self.host)
        {
            return respond(
                stream,
                200,
                "text/html; charset=utf-8",
                INDEX_HTML.as_bytes(),
            );
        }
        if let Err(rejection) = self.answer(stream, &request) {
            self.refuse(stream, &rejection);
        }
    }

    fn answer(&self, stream: &mut TcpStream, request: &Request) -> Result<(), Rejection> {
        let (path, query) = request
            .target
            .split_once('?')
            .unwrap_or((&request.target, ""));
        let route = Route::find(&request.method, path);
        let access = Access {
            hosts: &[&self.host],
            origin: &self.origin,
            execution: self.execution,
        };
        // Access comes first, so an unknown path tells nothing to a caller without a token.
        let checked = *route.as_ref().unwrap_or(&Route::Capabilities);
        let (verdict, replaced) =
            lock(&self.token).admit(&access, checked, request, Instant::now());
        if let Some(token) = replaced {
            // `println!` would panic if the terminal is gone.
            let _ = writeln!(
                std::io::stdout(),
                "session expired; new access token: {token}"
            );
        }
        let generation = verdict?;
        let (status, body) = match route? {
            Route::Capabilities => record(200, &self.jobs.capabilities())?,
            Route::Create => {
                let key = request.idempotency_key.as_deref().ok_or_else(|| {
                    reject(ErrorCode::Invalid, "an Idempotency-Key header is required")
                })?;
                let create: OperationRequest = parse_body(&request.body)?;
                if create.project_id != PROJECT {
                    return Err(reject(ErrorCode::NotFound, "no such route or job"));
                }
                record(202, &self.jobs.submit(key, create)?)?
            }
            Route::List => {
                let cursor = query.split('&').find_map(|p| p.strip_prefix("cursor="));
                record(200, &self.jobs.list(PROJECT, cursor)?)?
            }
            Route::Show(id) => record(200, &self.jobs.snapshot(PROJECT, id)?)?,
            Route::Result(id) => record(200, &self.jobs.result(PROJECT, id)?)?,
            Route::Control(id, control) => {
                let body: ControlRequest = parse_body(&request.body)?;
                let (outcome, snapshot) = self.jobs.control(PROJECT, id, control, &body)?;
                let status = match outcome {
                    ControlOutcome::Accepted => 202,
                    ControlOutcome::AlreadyEnded => 200,
                };
                record(status, &snapshot)?
            }
            Route::Events(id) => {
                let events = self
                    .jobs
                    .subscribe(PROJECT, id, request.last_event_id.as_deref())?;
                self.stream(stream, events, generation);
                return Ok(());
            }
        };
        respond(stream, status, "application/json", &body);
        Ok(())
    }

    fn stream(&self, stream: &mut TcpStream, mut events: Subscription, generation: u64) {
        let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\
                    X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n";
        if stream.write_all(head.as_bytes()).is_err() {
            return;
        }
        let mut sent = Instant::now();
        while lock(&self.token).generation == generation {
            let frame = match events.next(Duration::from_secs(1)) {
                Next::Event(event) => match event.sse_frame() {
                    Ok(frame) => frame,
                    Err(_) => return,
                },
                // A comment finds a client that left a job which sends nothing.
                Next::Idle if sent.elapsed() >= HEARTBEAT => ":\n\n".into(),
                Next::Idle => continue,
                Next::Ended => return,
            };
            if stream.write_all(frame.as_bytes()).is_err() {
                return;
            }
            sent = Instant::now();
        }
    }
}

// The client.

#[derive(Debug)]
enum Fail {
    Local(CliError),
    Refused(ErrorBody),
    Unreachable(String),
}

impl From<CliError> for Fail {
    fn from(error: CliError) -> Self {
        Self::Local(error)
    }
}

impl From<std::io::Error> for Fail {
    fn from(error: std::io::Error) -> Self {
        Self::Local(error.into())
    }
}

/// A refusal made on this side, before any request.
impl From<Rejection> for Fail {
    fn from(rejection: Rejection) -> Self {
        Self::Refused(ErrorBody::new(&rejection, "local"))
    }
}

struct Client {
    addr: SocketAddr,
    token: String,
}

impl Client {
    fn connect(server: &Server) -> Result<Self, Fail> {
        let usage = |text: String| Fail::Local(CliError::Usage(text));
        let url = server
            .url
            .clone()
            .or_else(|| std::env::var(URL_ENV).ok())
            .ok_or_else(|| usage(format!("give --url or set {URL_ENV}")))?;
        let addr = url
            .strip_prefix("http://")
            .and_then(|a| a.trim_end_matches('/').parse::<SocketAddr>().ok())
            // The token is never sent off this machine.
            .filter(|a| a.ip().is_loopback())
            .ok_or_else(|| usage("the server URL must be http://127.0.0.1:PORT".into()))?;
        let token = std::env::var(TOKEN_ENV)
            .ok()
            .filter(|t| is_id(t))
            .ok_or_else(|| usage(format!("set {TOKEN_ENV} to the token the server printed")))?;
        Ok(Self { addr, token })
    }

    /// Sends one request and returns the status and the body still to read.
    fn open(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
        timeout: Duration,
    ) -> Result<(u16, BufReader<TcpStream>), Fail> {
        let lost = |e: std::io::Error| {
            Fail::Unreachable(format!("cannot reach the job server at {}: {e}", self.addr))
        };
        let mut stream = TcpStream::connect_timeout(&self.addr, IO_TIMEOUT).map_err(lost)?;
        stream.set_read_timeout(Some(timeout)).map_err(lost)?;
        stream.set_write_timeout(Some(IO_TIMEOUT)).map_err(lost)?;
        let mut head = format!(
            "{method} /api/v2/{path} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\n\
             Content-Length: {}\r\nConnection: close\r\n",
            self.addr,
            self.token,
            body.len()
        );
        for (name, value) in headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes()).map_err(lost)?;
        stream.write_all(body).map_err(lost)?;
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        let mut status = None;
        loop {
            line.clear();
            if (&mut reader)
                .take(8192)
                .read_line(&mut line)
                .map_err(lost)?
                == 0
            {
                return Err(Fail::Unreachable(
                    "the job server closed the connection".into(),
                ));
            }
            if status.is_none() {
                status = line.split_whitespace().nth(1).and_then(|s| s.parse().ok());
                if status.is_none() {
                    return Err(Fail::Unreachable("not a job server answer".into()));
                }
            } else if line.trim_end().is_empty() {
                break;
            }
        }
        Ok((status.unwrap_or_default(), reader))
    }

    fn call<T: Record>(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Result<T, Fail> {
        let (status, reader) = self.open(method, path, headers, body, IO_TIMEOUT)?;
        answer(status, reader)
    }

    fn snapshot(&self, id: &str) -> Result<Snapshot, Fail> {
        self.call("GET", &format!("jobs/{id}"), &[], b"")
    }

    /// Sends a control for the attempt and checkpoint that `seen` shows.
    fn control(&self, seen: &Snapshot, control: Control, pause: bool) -> Result<Snapshot, Fail> {
        let checkpoint = seen
            .checkpoint
            .as_ref()
            .filter(|_| control == Control::Resume);
        let body = serde_json::to_vec(&ControlRequest {
            schema: SCHEMA.into(),
            schema_version: SCHEMA_VERSION,
            attempt: seen.latest.attempt,
            pause,
            checkpoint: checkpoint.map(|c| c.digest.clone()),
        })
        .map_err(std::io::Error::from)?;
        let path = format!("jobs/{}/{}", seen.latest.job_id, control.as_str());
        self.call("POST", &path, &[], &body)
    }

    /// Reads events after `last` until the job stops or the state must be read again. Returns
    /// whether any event applied.
    fn events(&self, mut last: Envelope, show: &mut dyn FnMut(&Envelope)) -> Result<bool, Fail> {
        let cursor = last.sequence.0.to_string();
        let (status, mut reader) = self.open(
            "GET",
            &format!("jobs/{}/events", last.job_id),
            &[("Last-Event-ID", &cursor)],
            b"",
            STALE_AFTER,
        )?;
        if status != 200 {
            return answer::<Snapshot>(status, reader).map(|_| false);
        }
        let mut applied = false;
        let mut line = String::new();
        loop {
            line.clear();
            let read = (&mut reader)
                .take(2 * MAX_EVENT_BYTES as u64)
                .read_line(&mut line)
                .map_err(|_| Fail::Unreachable("stale: no data from the job server".into()))?;
            if read == 0 {
                return Ok(applied);
            }
            let Some(data) = line.strip_prefix("data: ") else {
                continue;
            };
            let event: Envelope = parse(data.trim_end().as_bytes())?;
            if event.sequence <= last.sequence {
                continue;
            }
            if event.event_type == EventType::Resync
                || event.sequence.0 != last.sequence.0 + 1
                || last.check_next(&event).is_err()
            {
                return Ok(applied);
            }
            show(&event);
            applied = true;
            if stopped(event.state) {
                return Ok(true);
            }
            last = event;
        }
    }
}

fn answer<T: Record>(status: u16, reader: BufReader<TcpStream>) -> Result<T, Fail> {
    let mut body = Vec::new();
    reader
        .take(MAX_RESPONSE_BYTES)
        .read_to_end(&mut body)
        .map_err(|e| Fail::Unreachable(format!("the job server stopped answering: {e}")))?;
    if status >= 300 {
        return Err(Fail::Refused(parse(&body)?));
    }
    Ok(parse(&body)?)
}

fn control(
    server: &Server,
    id: String,
    control: Control,
    pause: bool,
    out: &mut dyn Write,
) -> Result<(), Fail> {
    let client = Client::connect(server)?;
    let seen = client.snapshot(&checked(id)?)?;
    print(out, &client.control(&seen, control, pause)?)?;
    Ok(())
}

/// Whether nothing more happens without a caller.
fn stopped(state: State) -> bool {
    state.is_terminal() || matches!(state, State::Interrupted | State::Paused)
}

fn line(event: &Envelope) -> String {
    let mut text = format!(
        "{} {} {}.{}s",
        event.state.as_str(),
        event.stage.map_or("-", |s| s.as_str()),
        event.elapsed_ms.0 / 1000,
        event.elapsed_ms.0 % 1000 / 100
    );
    for metric in &event.metrics {
        let number = |d: Option<Decimal>| d.map_or("unavailable".into(), |d| d.0.to_string());
        text.push_str(&format!("  {} {}", metric.name, number(metric.value)));
        if let Some(total) = metric.total {
            text.push_str(&format!("/{}", total.0));
        }
    }
    if let Some(error) = &event.error {
        text.push_str(&format!("  {}: {}", error.code, error.message));
    }
    text
}

/// Follows a job, reconnecting as OPS-1 says, until it stops or the server refuses.
fn follow(client: &Client, id: &str, progress: Progress) -> Result<Snapshot, Fail> {
    let mut shown = Decimal(0);
    let mut show = |event: &Envelope| {
        if event.sequence <= shown || progress.quiet {
            return;
        }
        shown = event.sequence;
        if progress.progress_json {
            if let Ok(json) = serde_json::to_string(event) {
                eprintln!("{json}");
            }
        } else if event.event_type != EventType::Heartbeat {
            eprintln!("{}", line(event));
        }
    };
    let mut retries = 0;
    loop {
        let attempt = client.snapshot(id).and_then(|snapshot| {
            show(&snapshot.latest);
            if stopped(snapshot.latest.state) {
                return Ok((Some(snapshot), false));
            }
            client
                .events(snapshot.latest, &mut show)
                .map(|applied| (None, applied))
        });
        let why = match attempt {
            Ok((Some(snapshot), _)) => return Ok(snapshot),
            Ok((None, true)) => {
                retries = 0;
                continue;
            }
            Ok((None, false)) => None,
            Err(Fail::Refused(body)) if body.code == ErrorCode::StaleCursor => None,
            Err(Fail::Unreachable(why)) => Some(why),
            Err(other) => return Err(other),
        };
        let wait = RETRY_SECONDS[retries.min(RETRY_SECONDS.len() - 1)];
        retries += 1;
        if let Some(why) = why
            && !progress.quiet
        {
            eprintln!("reconnecting in {wait} s: {why}");
        }
        thread::sleep(Duration::from_secs(wait));
    }
}

/// The exit code of a job that stopped. A violation is a finding of a completed campaign; a job that
/// did not complete keeps its own code, and its findings stay in the printed record.
fn outcome(snapshot: &Snapshot) -> i32 {
    let latest = &snapshot.latest;
    match latest.state {
        State::Completed => {
            let found = latest
                .metrics
                .iter()
                .any(|m| m.name == "findings" && m.value.is_some_and(|v| v.0 > 0));
            if found { EXIT_VIOLATIONS } else { EXIT_OK }
        }
        State::Failed => match latest.error.as_ref().map(|e| e.code.as_str()) {
            Some("unknown-target" | "no-producer") => EXIT_UNSUPPORTED,
            _ => crate::EXIT_SETUP,
        },
        _ => EXIT_STOPPED,
    }
}

fn finish(client: &Client, id: &str, progress: Progress, out: &mut dyn Write) -> Result<i32, Fail> {
    let snapshot = follow(client, id, progress)?;
    print(out, &snapshot)?;
    Ok(outcome(&snapshot))
}

impl From<Fail> for tui::Failure {
    fn from(fail: Fail) -> Self {
        match fail {
            Fail::Unreachable(why) => Self::Unreachable(why),
            Fail::Refused(body) => {
                let text = format!("{} ({})", body.message, code_name(body.code));
                if body.code == ErrorCode::Expired {
                    Self::Ended(text)
                } else {
                    Self::Refused(text)
                }
            }
            Fail::Local(error) => Self::Refused(error.to_string()),
        }
    }
}

impl tui::Service for Client {
    fn jobs(&mut self) -> Result<Vec<Value>, tui::Failure> {
        // shortcut: the newest page only; follow `next_cursor` when older jobs must be browsed.
        let list: JobList = self.call("GET", "jobs", &[], b"")?;
        list.jobs
            .iter()
            .map(|job| serde_json::to_value(job).map_err(|e| tui::Failure::Refused(e.to_string())))
            .collect()
    }

    fn control(&mut self, job: &Value, action: tui::Action) -> Result<(), tui::Failure> {
        let seen: Snapshot = serde_json::from_value(job.clone())
            .map_err(|e| tui::Failure::Refused(e.to_string()))?;
        let (control, pause) = match action {
            tui::Action::Cancel => (Control::Cancel, false),
            tui::Action::Checkpoint => (Control::Checkpoint, false),
            tui::Action::Pause => (Control::Checkpoint, true),
            tui::Action::Resume => (Control::Resume, false),
        };
        Client::control(self, &seen, control, pause)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_idle_session_expires_and_is_replaced() {
        let start = Instant::now();
        let mut token = Token::new(start).unwrap();
        let access = Access {
            hosts: &["127.0.0.1:1"],
            origin: "http://127.0.0.1:1",
            execution: false,
        };
        let old = token.value.clone();
        let request = Request {
            method: "GET".into(),
            target: "/api/v2/jobs".into(),
            origin: None,
            host: Some("127.0.0.1:1".into()),
            authorization: Some(format!("Bearer {old}")),
            last_event_id: None,
            idempotency_key: None,
            body: Vec::new(),
        };
        let almost = start + SESSION_IDLE - Duration::from_secs(1);
        let (kept, none) = token.admit(&access, Route::List, &request, almost);
        assert!(kept == Ok(0) && none.is_none());
        let late = almost + SESSION_IDLE;
        let (expired, new) = token.admit(&access, Route::List, &request, late);
        assert_eq!(expired.unwrap_err().code, ErrorCode::Expired);
        assert!(new.is_some_and(|n| n != old && token.value == n) && token.generation == 1);
        let (again, none) = token.admit(&access, Route::List, &request, late);
        assert!(again.is_err() && none.is_none());
    }
}
