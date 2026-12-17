//! Provider workloads run in bounded workers, and campaign artifacts are not overwritten.

use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const SCAN: &str = "GET /api/scan?input=11111111111111111111111111111111&cluster=devnet HTTP/1.1\r\nHost: localhost\r\n\r\n";

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A local endpoint that accepts connections and never answers, so an RPC call hangs.
fn tarpit() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        let held: Vec<TcpStream> = listener.incoming().map_while(Result::ok).take(64).collect();
        thread::sleep(Duration::from_secs(120));
        drop(held);
    });
    format!("http://{address}")
}

fn serve(rpc: &str, deadline_secs: &str) -> (Server, String) {
    let address = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    let child = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .args(["serve", "--bind", &address])
        .env("TOKENSCOPE_RPC_DEVNET", rpc)
        .env("TOKENSCOPE_SERVE_DEADLINE_SECS", deadline_secs)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let server = Server(child);
    for _ in 0..200 {
        if status(&address, "GET /health HTTP/1.1\r\n\r\n") == Some(200) {
            return (server, address);
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("server did not start");
}

fn send(address: &str, request: &str) -> std::io::Result<TcpStream> {
    let mut stream = TcpStream::connect(address)?;
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    stream.write_all(request.as_bytes())?;
    Ok(stream)
}

fn status(address: &str, request: &str) -> Option<u16> {
    let mut reply = String::new();
    send(address, request)
        .ok()?
        .read_to_string(&mut reply)
        .ok()?;
    reply.split(' ').nth(1)?.parse().ok()
}

#[test]
fn a_workload_past_its_deadline_is_stopped() {
    let (_server, address) = serve(&tarpit(), "2");
    let started = Instant::now();
    assert_eq!(status(&address, SCAN), Some(504));
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn a_client_that_disconnects_frees_its_worker() {
    let (_server, address) = serve(&tarpit(), "100");
    let clients: Vec<TcpStream> = (0..8).map(|_| send(&address, SCAN).unwrap()).collect();
    thread::sleep(Duration::from_secs(1));
    assert_eq!(status(&address, "GET /health HTTP/1.1\r\n\r\n"), Some(503));
    drop(clients);
    thread::sleep(Duration::from_secs(2));
    assert_eq!(status(&address, "GET /health HTTP/1.1\r\n\r\n"), Some(200));
}

#[test]
fn a_different_campaign_in_the_same_directory_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_tokenscope"))
            .args([
                "run",
                "--target",
                "demo-escrow-vulnerable",
                "--count",
                "0",
                "--out",
            ])
            .arg(dir.path())
            .output()
            .unwrap()
            .status
            .code()
    };
    assert_eq!(run(), Some(1));
    assert_eq!(run(), Some(1), "an identical result may be written again");
    let campaign = fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
        .join("campaign.json");
    let other = fs::read_to_string(&campaign).unwrap().replacen(
        "demo-escrow-vulnerable",
        "another-tenant-result",
        1,
    );
    fs::write(&campaign, &other).unwrap();
    assert_eq!(run(), Some(3));
    assert_eq!(fs::read_to_string(&campaign).unwrap(), other);
}

#[test]
fn readiness_and_metrics_need_a_configured_token() {
    let token = "synthetic-token-0123456789";
    let get = |address: &str, path: &str, bearer: Option<&str>| {
        let header = bearer.map_or_else(String::new, |t| format!("Authorization: Bearer {t}\r\n"));
        let mut reply = String::new();
        send(
            address,
            &format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n{header}\r\n"),
        )
        .unwrap()
        .read_to_string(&mut reply)
        .unwrap();
        reply
    };
    let (_open, address) = serve(&tarpit(), "1");
    for path in ["/api/ready", "/api/metrics"] {
        assert!(
            get(&address, path, None).starts_with("HTTP/1.1 404"),
            "{path}"
        );
    }

    let rpc = tarpit();
    let bind = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    let _guarded = Server(
        Command::new(env!("CARGO_BIN_EXE_tokenscope"))
            .args(["serve", "--bind", &bind])
            .env("TOKENSCOPE_RPC_DEVNET", &rpc)
            .env("TOKENSCOPE_SERVE_DEADLINE_SECS", "1")
            .env("TOKENSCOPE_SERVE_TOKEN", token)
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    for _ in 0..200 {
        if status(&bind, "GET /health HTTP/1.1\r\n\r\n") == Some(200) {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    assert!(get(&bind, "/api/ready", None).starts_with("HTTP/1.1 401"));
    assert!(get(&bind, "/api/ready", Some(token)).contains(r#""ready":true"#));
    let scan = "/api/scan?input=11111111111111111111111111111111&cluster=devnet";
    assert!(get(&bind, scan, Some(token)).starts_with("HTTP/1.1 504"));
    let metrics = get(&bind, "/api/metrics", Some(token));
    assert!(metrics.contains(r#""deadline_stops_total":1"#), "{metrics}");
    assert!(
        !metrics.contains(token) && !metrics.contains(&rpc),
        "{metrics}"
    );
}
