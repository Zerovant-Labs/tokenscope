//! R3 M03: `tokenscope jobs` against a real loopback server and the built escrow programs.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::Path,
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use tokenscope_cli::r3::operation::{Envelope, JobList, JobResult, Record, Snapshot, parse};

const BINARY: &str = env!("CARGO_BIN_EXE_tokenscope");
/// Enough generated cases to still be running when a test acts on the job.
const LONG: &str = "8000";

struct Server {
    process: Child,
    url: String,
    token: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn serve(dir: &Path, execution: bool) -> Server {
    let mut command = Command::new(BINARY);
    command.args(["jobs", "serve", "--dir"]).arg(dir);
    command
        .arg("--programs")
        .arg(tokenscope_adapter::default_program_dir());
    if execution {
        command.arg("--allow-execution");
    }
    let mut process = command.stdout(Stdio::piped()).spawn().unwrap();
    let mut lines = BufReader::new(process.stdout.take().unwrap()).lines();
    let mut after = |prefix: &str| {
        let line = lines.next().unwrap().unwrap();
        line.strip_prefix(prefix)
            .unwrap_or_else(|| panic!("{line}"))
            .to_string()
    };
    let url = after("TokenScope jobs: ");
    let token = after("access token: ");
    Server {
        process,
        url,
        token,
    }
}

impl Server {
    fn jobs(&self, args: &[&str]) -> Output {
        Command::new(BINARY)
            .arg("jobs")
            .args(args)
            .env("TOKENSCOPE_JOBS_URL", &self.url)
            .env("TOKENSCOPE_JOBS_TOKEN", &self.token)
            .output()
            .unwrap()
    }

    fn start(&self, dir: &Path, target: &str, generated: &str, more: &[&str]) -> Output {
        let dir = dir.to_str().unwrap();
        let mut args = vec!["start", "--dir", dir, "--target", target];
        args.extend(["--generated", generated]);
        args.extend(more);
        self.jobs(&args)
    }

    fn started(&self, dir: &Path, target: &str, generated: &str) -> String {
        let out = self.start(dir, target, generated, &[]);
        record::<Snapshot>(&out, 0).latest.job_id
    }

    fn host(&self) -> &str {
        self.url.strip_prefix("http://").unwrap()
    }

    /// One raw request: the status and the body.
    fn send(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> (u16, String) {
        let mut stream = TcpStream::connect(self.host()).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(20)))
            .unwrap();
        let mut request = format!("{method} {path} HTTP/1.1\r\n");
        for (name, value) in headers {
            request.push_str(&format!("{name}: {value}\r\n"));
        }
        request.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        assert!(!head.contains("Access-Control-"), "{head}");
        (
            head.split(' ').nth(1).unwrap().parse().unwrap(),
            body.to_string(),
        )
    }

    /// A request with this server's host and token.
    fn admitted(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> (u16, String) {
        let bearer = format!("Bearer {}", self.token);
        let mut all = vec![("Host", self.host()), ("Authorization", bearer.as_str())];
        all.extend(headers);
        self.send(method, path, &all, body)
    }
}

/// Checks the exit code and reads standard output as exactly one record.
fn record<T: Record>(out: &Output, code: i32) -> T {
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(code), "{stderr}");
    parse(&out.stdout).unwrap_or_else(|e| panic!("{e:?}: {stderr}"))
}

fn state(snapshot: &Snapshot) -> &str {
    snapshot.latest.state.as_str()
}

fn until(server: &Server, id: &str, done: impl Fn(&Snapshot) -> bool) -> Snapshot {
    let end = Instant::now() + Duration::from_secs(120);
    loop {
        let snapshot: Snapshot = record(&server.jobs(&["show", id]), 0);
        if done(&snapshot) {
            return snapshot;
        }
        assert!(Instant::now() < end, "still {}", state(&snapshot));
        thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn two_jobs_one_cancelled_and_the_other_opened_after_reconnecting() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("jobs");
    let server = serve(&store, true);
    let cancelled = server.started(&store, "demo-escrow-corrected", LONG);
    let other = server.started(&store, "demo-escrow-vulnerable", "0");

    let out = server.jobs(&["cancel", &cancelled]);
    record::<Snapshot>(&out, 0);
    let stopped: Snapshot = record(&server.jobs(&["follow", &cancelled, "--quiet"]), 6);
    assert_eq!(state(&stopped), "cancelled");

    // Each command is a new connection. A completed campaign with findings exits 1.
    let followed = server.jobs(&["follow", &other]);
    let done: Snapshot = record(&followed, 1);
    assert_eq!(state(&done), "completed");
    let progress = String::from_utf8(followed.stderr).unwrap();
    assert!(
        progress.contains("completed") && progress.contains("findings"),
        "{progress}"
    );
    let quiet = server.jobs(&["follow", &other, "--quiet"]);
    assert_eq!(record::<Snapshot>(&quiet, 1), done);
    assert!(quiet.stderr.is_empty());
    let lines = server.jobs(&["follow", &other, "--progress-json"]);
    for line in String::from_utf8(lines.stderr).unwrap().lines() {
        parse::<Envelope>(line.as_bytes()).unwrap();
    }

    let list: JobList = record(&server.jobs(&["list"]), 0);
    let ids: Vec<&str> = list.jobs.iter().map(|j| j.latest.job_id.as_str()).collect();
    assert_eq!(ids, [other.as_str(), cancelled.as_str()]);

    // The result route answers with a reference. The contract has no route for the artifact.
    let (status, body) = server.admitted("GET", &format!("/api/v2/jobs/{other}/result"), &[], "");
    let result: JobResult = parse(body.as_bytes()).unwrap();
    assert_eq!((status, Some(result.result)), (200, done.result.clone()));

    // The stream replays the newest events in OPS-1 frames and ends with the job.
    let before = (done.latest.sequence.0 - 1).to_string();
    let path = format!("/api/v2/jobs/{other}/events");
    let (status, frames) = server.admitted("GET", &path, &[("Last-Event-ID", &before)], "");
    let id = done.latest.sequence.0;
    assert_eq!(status, 200);
    assert!(
        frames.starts_with(&format!("id: {id}\nevent: state\ndata: {{")),
        "{frames}"
    );
    let (status, _) = server.admitted("GET", &path, &[("Last-Event-ID", "999999999")], "");
    assert_eq!(status, 409);
    assert_eq!(server.admitted("GET", &path, &[], "").0, 400);
}

#[test]
fn a_paused_campaign_resumes_and_a_restart_ends_the_session() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("jobs");
    let server = serve(&store, true);
    let id = server.started(&store, "demo-escrow-corrected", LONG);
    until(&server, &id, |s| state(s) == "running");
    let path = format!("/api/v2/jobs/{id}/result");
    assert_eq!(server.admitted("GET", &path, &[], "").0, 409);

    record::<Snapshot>(&server.jobs(&["checkpoint", &id, "--pause"]), 0);
    let paused: Snapshot = record(&server.jobs(&["follow", &id, "--quiet"]), 6);
    assert_eq!(state(&paused), "paused");
    assert!(paused.checkpoint.is_some());
    record::<Snapshot>(&server.jobs(&["resume", &id]), 0);
    let resumed = until(&server, &id, |s| state(s) == "running");
    assert_eq!(resumed.latest.attempt, 2);

    let old = server.token.clone();
    drop(server);
    let mut server = serve(&store, true);
    assert_ne!(server.token, old);
    let lost: Snapshot = record(&server.jobs(&["show", &id]), 0);
    assert_eq!(state(&lost), "interrupted");
    server.token = old;
    let refused = server.jobs(&["follow", &id]);
    assert_eq!(refused.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("(expired)"));
}

#[test]
fn refused_and_unsupported_requests_say_why_and_change_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("jobs");
    let server = serve(&store, true);

    let unknown = server.start(&store, "not-a-target", "0", &["--follow", "--quiet"]);
    let failed: Snapshot = record(&unknown, 4);
    assert_eq!(failed.latest.error.unwrap().code, "unknown-target");

    let first = server.start(&store, "demo-escrow-corrected", "0", &["--key", "once"]);
    let again = server.start(&store, "demo-escrow-corrected", "0", &["--key", "once"]);
    let id = record::<Snapshot>(&first, 0).latest.job_id;
    assert_eq!(record::<Snapshot>(&again, 0).latest.job_id, id);
    let other = server.start(&store, "demo-escrow-vulnerable", "0", &["--key", "once"]);
    assert_eq!(other.status.code(), Some(3));

    // A kind without a producer is unsupported, whatever the client.
    let request = json!({"schema": "tokenscope.operation.v1", "schema_version": 1,
        "project_id": "local", "target_id": "demo-escrow-corrected", "kind": "assessment",
        "input": {"digest": "0".repeat(64), "reference": format!("sha256:{}", "0".repeat(64))},
        "profile": {"name": "escrow", "version": "1"}, "backend": "mollusk",
        "budget": {"max_elapsed_ms": "1000", "max_cases": null, "max_memory_bytes": null}});
    let key = [("Idempotency-Key", "raw")];
    let (status, body) = server.admitted("POST", "/api/v2/jobs", &key, &request.to_string());
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        server
            .admitted("POST", "/api/v2/jobs", &[], &request.to_string())
            .0,
        400
    );
    let mut foreign: Value = request;
    foreign["project_id"] = json!("other");
    assert_eq!(
        server
            .admitted("POST", "/api/v2/jobs", &key, &foreign.to_string())
            .0,
        404
    );
    let list: JobList = record(&server.jobs(&["list"]), 0);
    assert_eq!(list.jobs.len(), 2);

    // Host, origin and token, in that order, and before the path is looked at.
    let host = ("Host", server.host());
    let bearer = format!("Bearer {}", server.token);
    let token = ("Authorization", bearer.as_str());
    for (path, headers, expected) in [
        ("/api/v2/jobs", vec![host], 401),
        ("/api/v2/nothing", vec![host], 401),
        (
            "/api/v2/jobs",
            vec![host, ("Authorization", "Bearer wrong")],
            401,
        ),
        ("/api/v2/jobs?token=x", vec![host], 401),
        ("/api/v2/jobs", vec![("Host", "evil.example"), token], 403),
        ("/api/v2/jobs", vec![token], 403),
        (
            "/api/v2/jobs",
            vec![host, token, ("Origin", "http://evil.example")],
            403,
        ),
        (
            "/api/v2/jobs",
            vec![host, token, ("Origin", server.url.as_str())],
            200,
        ),
        ("/api/v2/nothing", vec![host, token], 404),
        ("/api/scan?input=x", vec![host, token], 404),
        ("/", vec![("Host", "evil.example")], 403),
    ] {
        let (status, body) = server.send("GET", path, &headers, "");
        assert_eq!(status, expected, "{path} {headers:?} {body}");
    }
    let (status, page) = server.send("GET", "/", &[host], "");
    assert!(status == 200 && page.contains("<!DOCTYPE html>") && !page.contains(&server.token));
}

#[test]
fn execution_must_be_enabled_and_the_token_stays_on_this_machine() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("jobs");
    let server = serve(&store, false);
    let refused = server.start(&store, "demo-escrow-corrected", "0", &[]);
    assert_eq!(refused.status.code(), Some(3));
    let why = String::from_utf8(refused.stderr).unwrap();
    assert!(why.contains("local execution is not enabled"), "{why}");
    assert!(!why.contains(&server.token));
    let can = server.jobs(&["capabilities"]);
    assert!(
        String::from_utf8(can.stdout)
            .unwrap()
            .contains("\"execution_enabled\": false")
    );

    for url in [
        "http://192.0.2.1:80",
        "https://127.0.0.1:1",
        "http://example.com:80",
    ] {
        let out = server.jobs(&["list", "--url", url]);
        assert_eq!(out.status.code(), Some(2), "{url}");
    }
    assert_eq!(server.jobs(&["show", "a b"]).status.code(), Some(2));
    assert_eq!(server.jobs(&["ui"]).status.code(), Some(2));
}
