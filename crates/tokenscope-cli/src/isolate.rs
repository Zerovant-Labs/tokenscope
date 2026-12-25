//! Local isolation for provider workloads: each scan or batch runs in a separate copy of this
//! executable, with a scrubbed environment, a private temporary directory and resource limits,
//! and is killed when the client goes away or the deadline passes.
//!
//! This is process isolation on one machine. It does not remove the worker's network access or
//! confine its filesystem, and it is not a sandbox for hostile multi-tenant use.

use std::{
    fs,
    io::{ErrorKind, Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokenscope_scan::rpc::HttpRpc;

use crate::{
    ops::Stats,
    serve::{HttpResponse, route_request},
};

/// The hidden subcommand a worker process runs.
pub(crate) const WORKER_COMMAND: &str = "serve-worker";
const ENV_DEADLINE: &str = "TOKENSCOPE_SERVE_DEADLINE_SECS";
const ENV_MEMORY: &str = "TOKENSCOPE_SERVE_WORKER_MEMORY_MIB";
const DEFAULT_DEADLINE_SECS: u64 = 120;
const MAX_DEADLINE_SECS: u64 = 3600;
const MAX_RESPONSE_BYTES: u64 = 32 * 1024 * 1024;
const POLL: Duration = Duration::from_millis(20);
/// The only variables a worker inherits. Access tokens and everything else stay in the provider.
const INHERITED: [&str; 5] = [
    "TOKENSCOPE_RPC_MAINNET",
    "TOKENSCOPE_RPC_DEVNET",
    "TOKENSCOPE_RPC_TESTNET",
    "TOKENSCOPE_PROGRAM_DIR",
    "RUST_LOG",
];

/// How the provider starts and bounds workers.
#[derive(Debug, Clone)]
pub(crate) struct Isolation {
    executable: PathBuf,
    deadline: Duration,
    memory_mib: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct Job {
    method: String,
    target: String,
    body: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
struct Head {
    status: u16,
    reason: String,
    content_type: String,
    cache_control: String,
}

fn positive(name: &str, max: u64) -> Result<Option<u64>, String> {
    match std::env::var(name) {
        Ok(value) if !value.trim().is_empty() => match value.trim().parse::<u64>() {
            Ok(n) if (1..=max).contains(&n) => Ok(Some(n)),
            _ => Err(format!("{name} must be a whole number from 1 to {max}")),
        },
        _ => Ok(None),
    }
}

impl Isolation {
    pub(crate) fn from_env() -> Result<Self, String> {
        Ok(Self {
            executable: std::env::current_exe()
                .map_err(|e| format!("cannot locate this executable: {e}"))?,
            deadline: Duration::from_secs(
                positive(ENV_DEADLINE, MAX_DEADLINE_SECS)?.unwrap_or(DEFAULT_DEADLINE_SECS),
            ),
            memory_mib: positive(ENV_MEMORY, 1 << 20)?,
        })
    }

    /// Run one routed request in a worker and return its response.
    pub(crate) fn run(
        &self,
        method: &str,
        target: &str,
        body: &[u8],
        client: &TcpStream,
        stats: &Stats,
    ) -> HttpResponse {
        let job = Job {
            method: method.to_owned(),
            target: target.to_owned(),
            body: body.to_vec(),
        };
        let scratch = match Scratch::create() {
            Ok(scratch) => scratch,
            Err(_) => return failed("cannot create a private worker directory"),
        };
        let mut command = self.command();
        command
            .env_clear()
            .env("TMPDIR", &scratch.0)
            .env("HOME", &scratch.0)
            .current_dir(&scratch.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        for name in INHERITED {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        let Ok(child) = command.spawn() else {
            return failed("cannot start a worker");
        };
        self.supervise(child, &job, client, stats)
    }

    /// Whether the executable a worker needs is still there.
    pub(crate) fn available(&self) -> bool {
        self.executable.is_file()
    }

    #[cfg(unix)]
    fn command(&self) -> Command {
        // Limits are set by the shell before it replaces itself with the worker, so the workload
        // cannot raise them. Every argument is passed positionally.
        let mut command = Command::new("/bin/sh");
        command
            .args([
                "-c",
                r#"set -e; ulimit -t "$1"; ulimit -n 256; if [ -n "$2" ]; then ulimit -v "$2"; fi; exec "$0" "$3""#,
            ])
            .arg(&self.executable)
            .arg(self.deadline.as_secs().to_string())
            .arg(
                self.memory_mib
                    .map_or_else(String::new, |mib| (mib * 1024).to_string()),
            )
            .arg(WORKER_COMMAND);
        command
    }

    #[cfg(not(unix))]
    fn command(&self) -> Command {
        let mut command = Command::new(&self.executable);
        command.arg(WORKER_COMMAND);
        command
    }

    fn supervise(
        &self,
        mut child: Child,
        job: &Job,
        client: &TcpStream,
        stats: &Stats,
    ) -> HttpResponse {
        let started = Instant::now();
        let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            stop(&mut child);
            return failed("cannot talk to the worker");
        };
        let input = serde_json::to_vec(job).unwrap_or_default();
        thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
        let too_large = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&too_large);
        let reader = thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = stdout.take(MAX_RESPONSE_BYTES + 1).read_to_end(&mut bytes);
            flag.store(bytes.len() as u64 > MAX_RESPONSE_BYTES, Ordering::SeqCst);
            bytes
        });
        let status = loop {
            if let Ok(Some(status)) = child.try_wait() {
                break status;
            }
            let refusal = if disconnected(client) {
                stats.cancellations.fetch_add(1, Ordering::SeqCst);
                Some(failed("client disconnected"))
            } else if started.elapsed() >= self.deadline {
                stats.deadline_stops.fetch_add(1, Ordering::SeqCst);
                Some(HttpResponse::error_json(
                    504,
                    "Gateway Timeout",
                    "the request exceeded its deadline and was stopped",
                ))
            } else if too_large.load(Ordering::SeqCst) {
                Some(failed("the response exceeded its size limit"))
            } else {
                None
            };
            if let Some(response) = refusal {
                stop(&mut child);
                return response;
            }
            thread::sleep(POLL);
        };
        let bytes = reader.join().unwrap_or_default();
        if !status.success() || too_large.load(Ordering::SeqCst) {
            return failed("the workload stopped before producing a result");
        }
        parse(&bytes).unwrap_or_else(|| failed("the worker returned an unreadable result"))
    }
}

fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn failed(message: &str) -> HttpResponse {
    HttpResponse::error_json(500, "Internal Server Error", message)
}

/// Whether the client closed its side. Unread bytes hide a close; the deadline still applies.
fn disconnected(client: &TcpStream) -> bool {
    if client.set_nonblocking(true).is_err() {
        return true;
    }
    let gone = match client.peek(&mut [0]) {
        Ok(read) => read == 0,
        Err(error) => error.kind() != ErrorKind::WouldBlock,
    };
    client.set_nonblocking(false).is_err() || gone
}

fn parse(bytes: &[u8]) -> Option<HttpResponse> {
    let end = bytes.iter().position(|&b| b == b'\n')?;
    let head: Head = serde_json::from_slice(&bytes[..end]).ok()?;
    Some(HttpResponse::from_worker(
        head.status,
        head.reason,
        head.content_type,
        head.cache_control,
        bytes[end + 1..].to_vec(),
    ))
}

/// The worker process: one job from standard input, one response on standard output.
pub(crate) fn serve_worker(out: &mut dyn Write) -> std::io::Result<()> {
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input)?;
    let job: Job = serde_json::from_slice(&input)?;
    let response = route_request(&job.method, &job.target, &job.body, &HttpRpc::from_env());
    let head = Head {
        status: response.status,
        reason: response.reason.clone().into_owned(),
        content_type: response.content_type.clone().into_owned(),
        cache_control: response.cache_control.clone().into_owned(),
    };
    serde_json::to_writer(&mut *out, &head)?;
    out.write_all(b"\n")?;
    out.write_all(&response.body)?;
    out.flush()
}

struct Scratch(PathBuf);

impl Scratch {
    fn create() -> std::io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "tokenscope-worker-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        private_dir(&path)?;
        Ok(Self(path))
    }
}

#[cfg(unix)]
pub(crate) fn private_dir(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().mode(0o700).create(path)
}

#[cfg(not(unix))]
pub(crate) fn private_dir(path: &Path) -> std::io::Result<()> {
    fs::create_dir(path)
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
