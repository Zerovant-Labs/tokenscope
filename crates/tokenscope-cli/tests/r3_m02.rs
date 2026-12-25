//! R3 M02: the job coordinator, driven through real worker processes. The campaign tests run the
//! built escrow programs; the others use small shell workers to reach one failure each.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use tokenscope_cli::r3::{
    jobs::{Config, Coordinator, Next, Producer, Progress},
    operation::{
        Budget, Control, ControlOutcome, ControlRequest, Decimal, Envelope, ErrorCode, EventType,
        JobKind, Metric, OperationRequest, Profile, Record, Rejection, SCHEMA, SCHEMA_VERSION,
        Snapshot, Stage, State,
    },
};

const PROJECT: &str = "project-a";
const PATIENCE: Duration = Duration::from_secs(120);

fn campaign() -> Producer {
    let programs = tokenscope_adapter::default_program_dir();
    Producer::campaign(Path::new(env!("CARGO_BIN_EXE_tokenscope")), &programs).unwrap()
}

/// A worker that runs `script` after reading its spec. `emit` prints one update with a counter.
fn shell(kind: JobKind, script: &str) -> Producer {
    let kind_name = kind.as_str();
    let prelude = format!(
        r#"read -r spec
result=$(printf '%s' "$spec" | sed 's/.*"result":"\([^"]*\)".*/\1/')
evidence=$(printf '%s' "$spec" | sed 's/.*"evidence":"\([^"]*\)".*/\1/')
emit() {{ printf '{{"schema":"tokenscope.progress.v1","schema_version":1,"kind":"{kind_name}","state":"%s","stage":"%s","metrics":[{{"name":"cases","kind":"counter","unit":"cases","value":"%s","total":null,"quality":"measured"}}],"message":null,"error":%s}}\n' "$1" "$2" "$3" "${{4:-null}}"; }}
"#
    );
    Producer {
        kind,
        profiles: vec![Profile {
            name: "escrow".into(),
            version: "1".into(),
        }],
        backend: "mollusk".into(),
        program: "/bin/sh".into(),
        args: vec!["-c".into(), prelude + script],
        env: Vec::new(),
        identity: "0".repeat(64),
        format: "test".into(),
    }
}

/// Runs until asked to stop.
const WAIT: &str = "emit running execute 1; cat >/dev/null; exit 3";

struct Bench {
    dir: tempfile::TempDir,
    jobs: Coordinator,
}

fn root(dir: &tempfile::TempDir) -> PathBuf {
    dir.path().join("jobs-store")
}

fn bench(producers: Vec<Producer>) -> Bench {
    let dir = tempfile::tempdir().unwrap();
    let jobs = Coordinator::open(Config::new(root(&dir), producers)).unwrap();
    Bench { dir, jobs }
}

fn request(jobs: &Coordinator, kind: JobKind, target: &str, input: &[u8]) -> OperationRequest {
    OperationRequest {
        schema: SCHEMA.into(),
        schema_version: SCHEMA_VERSION,
        project_id: PROJECT.into(),
        target_id: target.into(),
        kind,
        input: jobs.put_input(PROJECT, input).unwrap(),
        profile: Profile {
            name: "escrow".into(),
            version: "1".into(),
        },
        backend: "mollusk".into(),
        budget: Budget {
            max_elapsed_ms: Decimal(PATIENCE.as_millis() as u64),
            max_cases: None,
            max_memory_bytes: None,
        },
    }
}

fn escrow_input(generated: usize, workers: usize) -> Vec<u8> {
    json!({"schema": "tokenscope.campaign-input.v1", "suite": "core", "seed": "7",
        "generated": generated, "workers": workers})
    .to_string()
    .into_bytes()
}

fn submit(jobs: &Coordinator, key: &str, kind: JobKind) -> String {
    let request = request(jobs, kind, "target", b"{}");
    jobs.submit(key, request).unwrap().latest.job_id
}

fn wait_for(
    jobs: &Coordinator,
    id: &str,
    what: &str,
    done: impl Fn(&Snapshot) -> bool,
) -> Snapshot {
    let started = Instant::now();
    loop {
        let snapshot = jobs.snapshot(PROJECT, id).unwrap();
        snapshot.validate().unwrap();
        if done(&snapshot) {
            return snapshot;
        }
        assert!(started.elapsed() < PATIENCE, "no {what}: {snapshot:?}");
        assert!(
            !snapshot.latest.state.is_terminal(),
            "ended before {what}: {snapshot:?}"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

fn wait_state(jobs: &Coordinator, id: &str, state: State) -> Snapshot {
    wait_for(jobs, id, state.as_str(), |s| s.latest.state == state)
}

fn metric<'a>(snapshot: &'a Snapshot, name: &str) -> Option<&'a Metric> {
    snapshot.latest.metrics.iter().find(|m| m.name == name)
}

fn value(snapshot: &Snapshot, name: &str) -> u64 {
    metric(snapshot, name)
        .and_then(|m| m.value)
        .map_or(0, |v| v.0)
}

fn ask(snapshot: &Snapshot, pause: bool, resume: bool) -> ControlRequest {
    ControlRequest {
        schema: SCHEMA.into(),
        schema_version: SCHEMA_VERSION,
        attempt: snapshot.latest.attempt,
        pause,
        checkpoint: resume.then(|| snapshot.checkpoint.clone().unwrap().digest),
    }
}

fn cancel(jobs: &Coordinator, id: &str) -> (ControlOutcome, Snapshot) {
    let now = jobs.snapshot(PROJECT, id).unwrap();
    jobs.control(PROJECT, id, Control::Cancel, &ask(&now, false, false))
        .unwrap()
}

fn code<T>(result: Result<T, Rejection>) -> ErrorCode {
    result.err().expect("a refusal").code
}

/// Reads a subscription to its end and checks that every event may follow the one before.
fn follow(jobs: &Coordinator, id: &str, from: &Envelope) -> Vec<Envelope> {
    let cursor = from.sequence.0.to_string();
    let mut events = jobs.subscribe(PROJECT, id, Some(&cursor)).unwrap();
    let mut seen = vec![from.clone()];
    let started = Instant::now();
    loop {
        match events.next(Duration::from_secs(1)) {
            Next::Event(event) => {
                event.validate().unwrap();
                seen.last().unwrap().check_next(&event).unwrap();
                seen.push(*event);
            }
            Next::Idle => assert!(started.elapsed() < PATIENCE, "stream did not end"),
            Next::Ended => return seen,
        }
    }
}

fn wait_dead(pid: &str) {
    let alive = || {
        Command::new("kill")
            .args(["-0", pid])
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success()
    };
    let started = Instant::now();
    while alive() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "{pid} still runs"
        );
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn two_real_escrow_jobs_are_isolated_and_one_is_cancelled() {
    let b = bench(vec![campaign()]);
    let start = |key: &str, target: &str, generated| {
        let input = escrow_input(generated, 2);
        let request = request(&b.jobs, JobKind::Campaign, target, &input);
        b.jobs.submit(key, request).unwrap()
    };
    let long = start("long", "demo-escrow-vulnerable", 2000).latest.job_id;
    let first = start("short", "demo-escrow-corrected", 0);
    let short = first.latest.job_id.clone();
    assert_eq!(
        (first.latest.state, first.latest.sequence),
        (State::Queued, Decimal(1))
    );

    let running = wait_for(&b.jobs, &long, "a finished case", |s| value(s, "cases") > 0);
    assert_eq!(running.latest.stage, Some(Stage::Execution));
    let total = metric(&running, "cases").unwrap().total;
    assert!(total.is_some_and(|t| t.0 > 2000));
    let (outcome, asked) = cancel(&b.jobs, &long);
    assert_eq!(outcome, ControlOutcome::Accepted);
    assert_eq!(asked.latest.state, State::CancelRequested);
    let cancelled = wait_state(&b.jobs, &long, State::Cancelled);
    assert!(cancelled.partial && cancelled.result.is_none() && cancelled.controls.is_empty());
    assert_eq!(cancel(&b.jobs, &long).0, ControlOutcome::AlreadyEnded);
    // The finished cases stay readable.
    let checkpoint = cancelled.checkpoint.unwrap().digest;
    let kept = b.jobs.artifact(PROJECT, &long, &checkpoint).unwrap();
    let kept: Value = serde_json::from_slice(&kept).unwrap();
    assert!(!kept["cases"].as_object().unwrap().is_empty());

    let last = b.jobs.snapshot(PROJECT, &short).unwrap();
    if last.latest.state.is_terminal() {
        // It ended first, so its last event is all there is to follow.
        assert_eq!(last.latest.state, State::Completed);
    } else {
        let events = follow(&b.jobs, &short, &last.latest);
        assert_eq!(events.last().unwrap().state, State::Completed);
    }
    let result = b.jobs.result(PROJECT, &short).unwrap();
    result.validate().unwrap();
    let digest = &result.result.digest;
    let bytes = b.jobs.artifact(PROJECT, &short, digest).unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    let campaign = tokenscope_model::Campaign::from_json(text).unwrap();
    assert_eq!(campaign.target, "demo-escrow-corrected");
    assert_eq!(campaign.totals().setup_errors, 0);
    let done = b.jobs.snapshot(PROJECT, &short).unwrap();
    assert_eq!(value(&done, "cases"), campaign.runs.len() as u64);
    assert_eq!(value(&done, "findings"), campaign.findings().count() as u64);
}

#[test]
fn a_paused_campaign_resumes_with_the_same_result() {
    let b = bench(vec![campaign()]);
    let input = escrow_input(40, 1);
    let one = request(&b.jobs, JobKind::Campaign, "demo-escrow-vulnerable", &input);
    let straight = b.jobs.submit("straight", one.clone()).unwrap();
    let straight = straight.latest.job_id;
    let id = b.jobs.submit("paused", one).unwrap().latest.job_id;

    let running = wait_for(&b.jobs, &id, "a finished case", |s| value(s, "cases") > 0);
    let pause = ask(&running, true, false);
    let (_, asked) = b
        .jobs
        .control(PROJECT, &id, Control::Checkpoint, &pause)
        .unwrap();
    assert_eq!(asked.latest.event_type, EventType::Evidence);
    let paused = wait_state(&b.jobs, &id, State::Paused);
    let before = value(&paused, "cases");
    assert!(paused.partial && paused.controls == [Control::Cancel, Control::Resume]);

    let resume = ask(&paused, false, true);
    let mut stale = resume.clone();
    stale.checkpoint = Some("f".repeat(64));
    let refused = b.jobs.control(PROJECT, &id, Control::Resume, &stale);
    assert_eq!(code(refused), ErrorCode::IncompatibleCheckpoint);
    assert_eq!(b.jobs.snapshot(PROJECT, &id).unwrap(), paused);

    let (_, resuming) = b
        .jobs
        .control(PROJECT, &id, Control::Resume, &resume)
        .unwrap();
    assert_eq!(
        (resuming.latest.state, resuming.latest.attempt),
        (State::Resuming, 2)
    );
    let events = follow(&b.jobs, &id, &paused.latest);
    assert_eq!(events.last().unwrap().state, State::Completed);
    let done = b.jobs.snapshot(PROJECT, &id).unwrap();
    assert!(value(&done, "cases.resumed") >= before && before > 0);
    let whole = wait_state(&b.jobs, &straight, State::Completed);
    assert_eq!(done.result, whole.result, "a pause changed the result");
}

#[test]
fn a_setup_failure_runs_no_case_and_has_no_result() {
    let missing = tempfile::tempdir().unwrap();
    let binary = Path::new(env!("CARGO_BIN_EXE_tokenscope"));
    let b = bench(vec![Producer::campaign(binary, missing.path()).unwrap()]);
    let run = |key: &str, target: &str, input: &[u8], cases: Option<u64>| {
        let mut request = request(&b.jobs, JobKind::Campaign, target, input);
        request.budget.max_cases = cases.map(Decimal);
        let id = b.jobs.submit(key, request).unwrap().latest.job_id;
        let failed = wait_state(&b.jobs, &id, State::Failed);
        assert!(failed.result.is_none() && metric(&failed, "cases").is_none());
        assert_eq!(code(b.jobs.result(PROJECT, &id)), ErrorCode::NotFound);
        failed.latest.error.unwrap().code
    };
    let target = "demo-escrow-corrected";
    let good = escrow_input(0, 1);
    assert_eq!(run("a", target, &good, None), "setup-failed");
    assert_eq!(run("b", "someone-elses", &good, None), "unknown-target");
    assert_eq!(run("c", target, b"{}", None), "invalid-input");
    assert_eq!(run("d", target, &escrow_input(0, 5), None), "invalid-input");
    assert_eq!(run("e", target, &good, Some(1)), "case-limit");
}

#[test]
fn a_partial_result_fails_the_job_and_stays_readable() {
    let error = r#"'{"code":"incomplete-evidence","message":"One case timed out."}'"#;
    let script = format!(
        r#"emit running execute 1; printf report > "$result"; emit failed cleanup 1 {error}; exit 3"#
    );
    let mut b = bench(vec![shell(JobKind::Assessment, &script)]);
    let id = submit(&b.jobs, "partial", JobKind::Assessment);
    let failed = wait_state(&b.jobs, &id, State::Failed);
    let check = |jobs: &Coordinator| {
        assert_eq!(jobs.snapshot(PROJECT, &id).unwrap(), failed);
        let result = jobs.result(PROJECT, &id).unwrap();
        result.validate().unwrap();
        assert!(result.partial && result.state == State::Failed);
        let digest = &result.result.digest;
        assert_eq!(jobs.artifact(PROJECT, &id, digest).unwrap(), b"report");
    };
    check(&b.jobs);
    assert_eq!(
        failed.latest.error.as_ref().unwrap().code,
        "incomplete-evidence"
    );
    drop(b.jobs);
    b.jobs = Coordinator::open(Config::new(root(&b.dir), Vec::new())).unwrap();
    check(&b.jobs);
}

/// The coordinator that `a_killed_coordinator_loses_no_finished_case` kills.
#[test]
#[ignore = "started by another test"]
fn killed_coordinator() {
    let Some(root) = std::env::var_os("R3_M02_ROOT") else {
        return;
    };
    let jobs = Coordinator::open(Config::new(root, vec![campaign()])).unwrap();
    let request = request(
        &jobs,
        JobKind::Campaign,
        "demo-escrow-vulnerable",
        &escrow_input(60, 1),
    );
    let id = jobs.submit("crash", request).unwrap().latest.job_id;
    let seen = wait_for(&jobs, &id, "two finished cases", |s| value(s, "cases") > 1);
    println!("\nSEEN {id} {}", seen.latest.sequence.0);
    thread::sleep(PATIENCE);
}

#[test]
fn a_killed_coordinator_loses_no_finished_case() {
    use std::io::{BufRead, BufReader};
    let dir = tempfile::tempdir().unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["killed_coordinator", "--exact", "--ignored", "--nocapture"])
        .env("R3_M02_ROOT", root(&dir))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let seen = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
        .find_map(|l| l.strip_prefix("SEEN ").map(str::to_owned));
    // A second coordinator cannot take a directory that is in use.
    let taken = Coordinator::open(Config::new(root(&dir), vec![campaign()])).is_err();
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(taken);
    let seen = seen.unwrap();
    let (id, sequence) = seen.split_once(' ').unwrap();

    // The orphaned worker sees the end of its input and stops by itself.
    thread::sleep(Duration::from_secs(1));
    let jobs = Coordinator::open(Config::new(root(&dir), vec![campaign()])).unwrap();
    let after = jobs.snapshot(PROJECT, id).unwrap();
    assert_eq!(after.latest.state, State::Interrupted);
    assert!(after.partial && after.controls.contains(&Control::Resume));
    assert!(
        after.latest.sequence.0 > sequence.parse().unwrap(),
        "a sequence was reused"
    );
    // The client's cursor is from before the crash: it must read the snapshot again.
    let old = jobs.subscribe(PROJECT, id, Some(sequence));
    assert_eq!(code(old), ErrorCode::StaleCursor);

    let resume = ask(&after, false, true);
    jobs.control(PROJECT, id, Control::Resume, &resume).unwrap();
    let events = follow(&jobs, id, &after.latest);
    assert_eq!(events.last().unwrap().state, State::Completed);
    let done = jobs.snapshot(PROJECT, id).unwrap();
    assert_eq!(done.latest.attempt, 2);
    assert!(value(&done, "cases.resumed") > 1);
}

#[test]
fn a_stopped_coordinator_interrupts_its_jobs_and_keeps_the_queue() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::new(root(&dir), vec![shell(JobKind::Campaign, WAIT)]);
    config.active_jobs = 1;
    let jobs = Coordinator::open(config.clone()).unwrap();
    let ids: Vec<String> = ["one", "two", "three"]
        .iter()
        .map(|key| submit(&jobs, key, JobKind::Campaign))
        .collect();
    wait_for(&jobs, &ids[0], "progress", |s| value(s, "cases") == 1);
    let waiting = jobs.snapshot(PROJECT, &ids[1]).unwrap();
    assert_eq!(waiting.latest.state, State::Queued);
    // A waiting job is cancelled without a worker.
    assert_eq!(cancel(&jobs, &ids[2]).1.latest.state, State::Cancelled);
    let mut events = jobs.subscribe(PROJECT, &ids[1], Some("1")).unwrap();
    jobs.shutdown();
    assert_eq!(events.next(Duration::ZERO), Next::Ended);
    drop(jobs);

    config.execution = false;
    let jobs = Coordinator::open(config.clone()).unwrap();
    let state = |id: &String| jobs.snapshot(PROJECT, id).unwrap().latest.state;
    let states: Vec<State> = ids.iter().map(state).collect();
    assert_eq!(
        states,
        [State::Interrupted, State::Queued, State::Cancelled]
    );
    let listed = jobs.list(PROJECT, None).unwrap();
    listed.validate().unwrap();
    let order = listed.jobs.iter().map(|s| &s.latest.job_id);
    assert!(order.eq([&ids[2], &ids[1], &ids[0]]), "not newest first");
    // Without execution a saved job can be read and cancelled, and not started.
    let capabilities = jobs.capabilities();
    capabilities.validate().unwrap();
    assert!(!capabilities.execution_enabled);
    let interrupted = jobs.snapshot(PROJECT, &ids[0]).unwrap();
    let resume = ask(&interrupted, false, true);
    let resume = jobs.control(PROJECT, &ids[0], Control::Resume, &resume);
    assert_eq!(code(resume), ErrorCode::Prohibited);
    let new = request(&jobs, JobKind::Campaign, "target", b"{}");
    assert_eq!(code(jobs.submit("four", new)), ErrorCode::Prohibited);
    assert_eq!(cancel(&jobs, &ids[1]).1.latest.state, State::Cancelled);
    drop(jobs);

    // The restart skipped the reserved sequences, so a cursor from before it is stale.
    config.execution = true;
    let jobs = Coordinator::open(config).unwrap();
    let resume = ask(&interrupted, false, true);
    jobs.control(PROJECT, &ids[0], Control::Resume, &resume)
        .unwrap();
    wait_state(&jobs, &ids[0], State::Running);
    let old = interrupted.latest.sequence.0.to_string();
    let old = jobs.subscribe(PROJECT, &ids[0], Some(&old));
    assert_eq!(code(old), ErrorCode::StaleCursor);
}

#[test]
fn a_crashed_worker_interrupts_and_a_changed_case_blocks_the_resume() {
    let crash = r#"printf '{}' > "$evidence/case.json"; emit running execute 1; kill -9 $$"#;
    let b = bench(vec![shell(JobKind::Campaign, crash)]);
    let id = submit(&b.jobs, "crash", JobKind::Campaign);
    let lost = wait_state(&b.jobs, &id, State::Interrupted);
    assert!(lost.partial && lost.latest.error.is_none());
    assert_eq!(value(&lost, "cases"), 1);
    let case = root(&b.dir)
        .join("jobs")
        .join(&id)
        .join("evidence/case.json");
    fs::write(&case, "[]").unwrap();
    let resume = ask(&lost, false, true);
    let refused = b.jobs.control(PROJECT, &id, Control::Resume, &resume);
    assert_eq!(code(refused), ErrorCode::IncompatibleCheckpoint);
    fs::write(&case, "{}").unwrap();
    b.jobs
        .control(PROJECT, &id, Control::Resume, &resume)
        .unwrap();
    let again = wait_for(&b.jobs, &id, "a second attempt's end", |s| {
        s.latest.attempt == 2 && s.latest.state == State::Interrupted
    });
    assert_eq!(value(&again, "cases"), 1);
}

#[test]
fn a_job_over_its_time_limit_is_stopped_and_reaped() {
    // It ignores the request to stop, so only the kill ends it.
    let stubborn =
        r#"echo $$ > "$evidence/pid"; emit running execute 1; while :; do sleep 0.05; done"#;
    let b = bench(vec![shell(JobKind::Campaign, stubborn)]);
    let mut limited = request(&b.jobs, JobKind::Campaign, "target", b"{}");
    limited.budget.max_elapsed_ms = Decimal(500);
    let started = Instant::now();
    let id = b.jobs.submit("slow", limited).unwrap().latest.job_id;
    let failed = wait_state(&b.jobs, &id, State::Failed);
    assert_eq!(failed.latest.error.unwrap().code, "time-limit");
    assert!(failed.partial && failed.checkpoint.is_some());
    assert!(started.elapsed() < Duration::from_secs(20));
    let pid = root(&b.dir).join("jobs").join(&id).join("evidence/pid");
    wait_dead(fs::read_to_string(pid).unwrap().trim());
    let metrics: Value = serde_json::from_str(&b.jobs.metrics()).unwrap();
    assert_eq!(metrics["deadline_stops_total"], 1);
}

#[test]
fn a_flooding_worker_is_coalesced_and_cannot_change_its_result() {
    let flood = r#"i=0; while [ $i -lt 3000 ]; do i=$((i+1)); emit running execute $i; done
echo 'not json'; head -c 100000 /dev/zero | tr '\0' x; echo
emit running execute 3001; printf data > "$result"; emit completed cleanup 3001"#;
    let b = bench(vec![shell(JobKind::Assessment, flood)]);
    let started = Instant::now();
    let id = submit(&b.jobs, "flood", JobKind::Assessment);
    let done = wait_state(&b.jobs, &id, State::Completed);
    // Four updates per second, besides the state changes and the first and last update.
    let most = 10 + started.elapsed().as_millis() as u64 / 250;
    assert!(done.latest.sequence.0 <= most, "{done:?}");
    assert_eq!(value(&done, "cases"), 3001);
    // Bad telemetry is counted and does not touch the result.
    assert_eq!(value(&done, "progress.rejected"), 2);
    let digest = done.result.unwrap().digest;
    assert_eq!(b.jobs.artifact(PROJECT, &id, &digest).unwrap(), b"data");
}

#[test]
fn a_slow_client_gets_a_resync_and_the_replay_is_bounded() {
    let b = bench(vec![shell(JobKind::Campaign, WAIT)]);
    let id = submit(&b.jobs, "slow-client", JobKind::Campaign);
    let running = wait_for(&b.jobs, &id, "progress", |s| value(s, "cases") == 1);
    let cursor = running.latest.sequence.0.to_string();
    let subscribe = |cursor: &str| b.jobs.subscribe(PROJECT, &id, Some(cursor));
    let mut slow = subscribe(&cursor).unwrap();
    let gone: Vec<_> = (0..15).map(|_| subscribe(&cursor).unwrap()).collect();
    assert_eq!(code(subscribe(&cursor)), ErrorCode::Quota);
    drop(gone);
    for _ in 0..520 {
        let checkpoint = ask(&running, false, false);
        b.jobs
            .control(PROJECT, &id, Control::Checkpoint, &checkpoint)
            .unwrap();
    }
    let Next::Event(event) = slow.next(Duration::ZERO) else {
        panic!("no resync");
    };
    assert_eq!(event.event_type, EventType::Resync);
    assert_eq!(slow.next(Duration::ZERO), Next::Ended);
    // 512 events are kept, so the first cursor is gone and a recent one still works.
    assert_eq!(code(subscribe(&cursor)), ErrorCode::StaleCursor);
    let now = b.jobs.snapshot(PROJECT, &id).unwrap();
    let recent = now.latest.sequence.0 - 100;
    let mut late = subscribe(&recent.to_string()).unwrap();
    for expected in recent + 1..=now.latest.sequence.0 {
        let Next::Event(event) = late.next(Duration::ZERO) else {
            panic!("no event {expected}");
        };
        assert_eq!(event.sequence.0, expected);
    }
    cancel(&b.jobs, &id);
    wait_state(&b.jobs, &id, State::Cancelled);
}

#[test]
fn requests_are_checked_and_scoped_to_their_project() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::new(root(&dir), vec![shell(JobKind::Campaign, WAIT)]);
    (config.active_jobs, config.queued_jobs) = (1, 1);
    let jobs = Coordinator::open(config).unwrap();
    let good = request(&jobs, JobKind::Campaign, "target", b"{}");
    let id = jobs.submit("key", good.clone()).unwrap().latest.job_id;

    // The same key and request give the same job; another request is a conflict.
    assert_eq!(jobs.submit("key", good.clone()).unwrap().latest.job_id, id);
    let refused = |key: &str, change: &dyn Fn(&mut OperationRequest)| {
        let mut request = good.clone();
        change(&mut request);
        code(jobs.submit(key, request))
    };
    assert_eq!(
        refused("key", &|r| r.target_id = "other".into()),
        ErrorCode::Conflict
    );
    assert_eq!(refused("../key", &|_| {}), ErrorCode::Invalid);
    assert_eq!(
        refused("k2", &|r| r.kind = JobKind::Monitor),
        ErrorCode::Unsupported
    );
    assert_eq!(
        refused("k3", &|r| r.backend = "litesvm".into()),
        ErrorCode::Unsupported
    );
    // An input stored by one project does not exist for another.
    assert_eq!(
        refused("k4", &|r| r.project_id = "project-b".into()),
        ErrorCode::NotFound
    );
    jobs.submit("waits", good.clone()).unwrap();
    assert_eq!(refused("full", &|_| {}), ErrorCode::Quota);

    assert_eq!(code(jobs.snapshot("project-b", &id)), ErrorCode::NotFound);
    let foreign = jobs.subscribe("project-b", &id, Some("1"));
    assert_eq!(code(foreign), ErrorCode::NotFound);
    let now = jobs.snapshot(PROJECT, &id).unwrap();
    let foreign = jobs.control("project-b", &id, Control::Cancel, &ask(&now, false, false));
    assert_eq!(code(foreign), ErrorCode::NotFound);
    assert!(jobs.list("project-b", None).unwrap().jobs.is_empty());
    assert_eq!(
        code(jobs.list(PROJECT, Some("nothing"))),
        ErrorCode::Invalid
    );
    assert_eq!(code(jobs.subscribe(PROJECT, &id, None)), ErrorCode::Invalid);
    let kinds = jobs.capabilities().kinds;
    assert!(
        kinds
            .iter()
            .all(|k| k.profiles.is_empty() == (k.kind != JobKind::Campaign))
    );
}

#[test]
fn an_unsaved_change_is_refused_and_a_damaged_job_is_left_alone() {
    let b = bench(vec![shell(JobKind::Campaign, WAIT)]);
    let id = submit(&b.jobs, "disk", JobKind::Campaign);
    let running = wait_for(&b.jobs, &id, "progress", |s| value(s, "cases") == 1);
    // A directory in the way makes the journal write fail, as a full disk does.
    let job = root(&b.dir).join("jobs").join(&id);
    let obstacle = job.join("job.json.tmp");
    fs::create_dir(&obstacle).unwrap();
    let ask = ask(&running, false, false);
    let refused = b.jobs.control(PROJECT, &id, Control::Cancel, &ask);
    assert_eq!(code(refused), ErrorCode::Unavailable);
    let unchanged = b.jobs.snapshot(PROJECT, &id).unwrap();
    assert_eq!(unchanged.latest.state, State::Running);
    fs::remove_dir(&obstacle).unwrap();
    b.jobs.control(PROJECT, &id, Control::Cancel, &ask).unwrap();
    wait_state(&b.jobs, &id, State::Cancelled);
    drop(b.jobs);

    let journal = fs::read_to_string(job.join("job.json")).unwrap();
    let torn = &journal[..journal.len() / 2];
    fs::write(job.join("job.json"), torn).unwrap();
    let jobs = Coordinator::open(Config::new(root(&b.dir), Vec::new())).unwrap();
    assert_eq!(jobs.unreadable(), std::slice::from_ref(&id));
    assert_eq!(code(jobs.snapshot(PROJECT, &id)), ErrorCode::NotFound);
    assert_eq!(fs::read_to_string(job.join("job.json")).unwrap(), torn);
}

#[cfg(unix)]
#[test]
fn the_workspace_must_be_private() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let open = || Coordinator::open(Config::new(root(&dir), Vec::new()));
    drop(open().unwrap());
    let mode = fs::metadata(root(&dir)).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
    fs::set_permissions(root(&dir), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(open().is_err());
}

#[test]
fn progress_1_fixtures_map_to_operation_states_and_stages() {
    // A copy of `fixtures/r3/PROGRESS-1/valid.json` from Framework task F01.
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/r3/progress-1-valid.json")).unwrap();
    let sequences = fixture["sequences"].as_object().unwrap().values();
    let mut read_all = 0;
    for update in sequences.flat_map(|s| s.as_array().unwrap()) {
        let kind: JobKind = serde_json::from_value(update["kind"].clone()).unwrap();
        let line = update.to_string();
        let read = Progress::read(line.as_bytes(), kind).unwrap();
        let state = read.state.as_str().replace('-', "_");
        assert_eq!(state, update["state"].as_str().unwrap());
        assert_eq!(read.stage.is_none(), update["stage"] == "cleanup");
        let metrics = update["metrics"].as_array().unwrap();
        assert_eq!(read.metrics.len(), metrics.len());
        for (metric, source) in read.metrics.iter().zip(metrics) {
            assert_eq!(metric.status.as_str(), source["quality"]);
        }
        let other = if kind == JobKind::Setup {
            JobKind::Export
        } else {
            JobKind::Setup
        };
        assert!(Progress::read(line.as_bytes(), other).is_err());
        read_all += 1;
    }
    assert!(read_all > 5);

    let update = |kind: &str, stage: &str| {
        json!({"schema": "tokenscope.progress.v1", "schema_version": 1, "kind": kind,
            "state": "running", "stage": stage, "metrics": [], "message": null, "error": null})
    };
    let stage = |kind: JobKind, stage: &str| {
        let line = update(kind.as_str(), stage).to_string();
        Progress::read(line.as_bytes(), kind).unwrap().stage
    };
    for (from, to) in [
        ("queue", Stage::Setup),
        ("handshake", Stage::Setup),
        ("prepare", Stage::Setup),
        ("fetch", Stage::Discovery),
        ("validate", Stage::Validate),
        ("execute", Stage::Execution),
        ("evaluate", Stage::Evaluation),
        ("minimize", Stage::Reduction),
        ("persist", Stage::Persist),
    ] {
        assert_eq!(stage(JobKind::Campaign, from), Some(to), "{from}");
    }
    assert_eq!(stage(JobKind::Export, "fetch"), Some(Stage::Collect));

    let sample = |name: &str| {
        json!({"name": name, "kind": "gauge", "unit": "events/s", "value": "1", "total": null,
            "quality": "measured"})
    };
    let mut rates = update("campaign", "execute");
    rates["metrics"] = json!([sample("rate/case")]);
    let read = Progress::read(rates.to_string().as_bytes(), JobKind::Campaign).unwrap();
    assert_eq!(read.metrics[0].name, "rate-per-case");
    assert_eq!(read.metrics[0].unit, "events-per-s");

    let refused = |field: &str, value: Value| {
        let mut update = update("campaign", "execute");
        update[field] = value;
        code(Progress::read(
            update.to_string().as_bytes(),
            JobKind::Campaign,
        ))
    };
    assert_eq!(refused("schema_version", json!(2)), ErrorCode::Unsupported);
    assert_eq!(
        refused("state", json!("cancel-requested")),
        ErrorCode::Invalid
    );
    assert_eq!(refused("stage", json!("format")), ErrorCode::Invalid);
    let collide = json!([sample("a+b"), sample("a=b")]);
    assert_eq!(refused("metrics", collide), ErrorCode::Invalid);
    assert_eq!(refused("path", json!("/tmp")), ErrorCode::Invalid);
    assert_eq!(refused("message", json!("a\u{1b}[31m")), ErrorCode::Invalid);
}
