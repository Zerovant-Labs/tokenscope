//! Black-box tests of `tokenscope monitor`: local, synthetic, and refusing anything that is not.

use std::{fs, path::PathBuf, process::Command};

fn ex(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/assess")
        .join(name)
        .to_str()
        .unwrap()
        .to_owned()
}

fn run(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .arg("monitor")
        .args(args)
        .env_remove("RUST_LOG")
        .output()
        .expect("spawn tokenscope");
    (
        o.status.code().expect("exit code"),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ts-monitor-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_synthetic_key_signs_a_report_that_assess_verify_then_authenticates() {
    let dir = scratch("sign");
    let seed = dir.join("seed.txt");
    let (code, out, err) = run(&[
        "keygen",
        "--seed-file",
        seed.to_str().unwrap(),
        "--key-id",
        "synthetic-test-key",
        "--format",
        "json",
    ]);
    assert_eq!(code, 0, "{err}");
    let key: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(fs::read_to_string(&seed).unwrap().starts_with("SYNTHETIC"));
    // The seed is never overwritten.
    let (code, _, _) = run(&[
        "keygen",
        "--seed-file",
        seed.to_str().unwrap(),
        "--key-id",
        "synthetic-test-key",
    ]);
    assert_ne!(code, 0);

    let (code, signed, err) = run(&[
        "sign",
        &ex("pilot-report-later.json"),
        "--key-id",
        "synthetic-test-key",
        "--seed-file",
        seed.to_str().unwrap(),
        "--signed-at",
        "2000",
    ]);
    assert_eq!(code, 0, "{err}");
    let signed_file = dir.join("signed.json");
    fs::write(&signed_file, &signed).unwrap();
    let signers = dir.join("signers.json");
    let mut doc: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(ex("signers.json")).unwrap()).unwrap();
    doc["keys"] = serde_json::json!([key["signers_entry"].clone()]);
    fs::write(&signers, doc.to_string()).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .args([
            "assess",
            "verify",
            signed_file.to_str().unwrap(),
            "--signers",
            signers.to_str().unwrap(),
            "--at",
            "3000",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&o.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&o.stderr)));
    assert_eq!(v["authentication"]["state"], "authenticated", "{v}");
    assert_eq!(o.status.code(), Some(0));
    fs::remove_dir_all(dir).ok();
}

#[test]
fn signing_refuses_a_key_that_is_not_synthetic() {
    let dir = scratch("refuse");
    let seed = dir.join("seed.txt");
    fs::write(
        &seed,
        "not-marked-0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n",
    )
    .unwrap();
    let (code, _, err) = run(&[
        "sign",
        &ex("pilot-report-later.json"),
        "--key-id",
        "synthetic-x",
        "--seed-file",
        seed.to_str().unwrap(),
    ]);
    assert_ne!(code, 0, "{err}");
    let (code, _, _) = run(&[
        "sign",
        &ex("pilot-report-later.json"),
        "--key-id",
        "production-key",
        "--seed-file",
        seed.to_str().unwrap(),
    ]);
    assert_ne!(code, 0);
    fs::remove_dir_all(dir).ok();
}

#[test]
fn send_refuses_https_and_a_remote_receiver_unless_allowed() {
    let dir = scratch("send");
    let secret = dir.join("secret.txt");
    fs::write(&secret, "a-synthetic-shared-secret-of-at-least-32-bytes\n").unwrap();
    let state = ex("monitor/state-four-subscriptions.json");
    let delivery = dir.join("delivery.json");
    // Remote plaintext is refused even when remote receivers are allowed; a remote https receiver needs the flag.
    for extra in [&[][..], &["--allow-non-loopback"][..]] {
        let (code, out, err) = run(&[
            &[
                "send",
                "--state",
                &state,
                "--delivery-state",
                delivery.to_str().unwrap(),
                "--consumer",
                "c",
                "--url",
                "http://203.0.113.9:9/x",
                "--secret-file",
                secret.to_str().unwrap(),
            ][..],
            extra,
        ]
        .concat());
        assert_ne!(code, 0, "{out}");
        assert!(
            err.contains("https"),
            "the refusal says a remote receiver needs https: {err}"
        );
    }
    let (code, _, err) = run(&[
        "send",
        "--state",
        &state,
        "--delivery-state",
        delivery.to_str().unwrap(),
        "--consumer",
        "c",
        "--url",
        "https://203.0.113.9:9/x",
        "--secret-file",
        secret.to_str().unwrap(),
    ]);
    assert_ne!(
        code, 0,
        "a remote https receiver needs --allow-non-loopback: {err}"
    );
    {
        let url = "https://127.0.0.1:1/x";
        let (code, out, err) = run(&[
            "send",
            "--state",
            &state,
            "--delivery-state",
            delivery.to_str().unwrap(),
            "--consumer",
            "c",
            "--url",
            url,
            "--secret-file",
            secret.to_str().unwrap(),
        ]);
        // https to a loopback host is allowed: with nothing listening the run stops and says so.
        assert_eq!(code, 0, "{url}: {err}");
        assert!(out.contains("stopped"), "{url}: {out}");
        assert!(
            !out.contains("a-synthetic-shared-secret"),
            "the secret is never printed"
        );
        assert!(
            !err.contains("a-synthetic-shared-secret"),
            "the secret is never printed"
        );
    }
    fs::remove_dir_all(dir).ok();
}

#[test]
fn subscriptions_status_and_poll_need_their_inputs() {
    let state = ex("monitor/state-four-subscriptions.json");
    let (code, out, err) = run(&["subscriptions", "--state", &state, "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("tokenscope-scan.subscriptions"), "{out}");
    let (code, out, err) = run(&["status", "--state", &state, "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("tokenscope-scan.delivery-status"), "{out}");
    // Polling needs an explicit cluster and endpoint; a missing state file is refused, not created.
    assert_ne!(run(&["poll", "--state", &state, "sub-1"]).0, 0);
    let (code, _, _) = run(&["subscriptions", "--state", "/nonexistent/state.json"]);
    assert_ne!(code, 0);
    assert_ne!(
        run(&[
            "poll",
            "--state",
            &state,
            "sub-1",
            "--cluster",
            "mars",
            "--rpc-url",
            "http://127.0.0.1:1"
        ])
        .0,
        0
    );
}
