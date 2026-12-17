//! RG-1 regression cases for the frozen required-property scope
//! (`docs/security/rg1-regression-cases.md`).
//!
//! `fixtures/rg1-b3df807` holds the declarations and campaigns of the superseded candidate, whose
//! inapplicable positions carry no reason. A replacement declaration is the historical one with
//! only the lock digest changed, so any other change to the scope fails here.

use std::{collections::BTreeSet, fs, path::Path, process::Command};

use serde_json::Value;

const FIXED: &str = "demo-escrow-corrected";
const VULNERABLE: &str = "demo-escrow-vulnerable";
const STEPS: [usize; 3] = [1, 2, 3];
/// Negative controls of the core suite: the program must reject them. Neither records an expected
/// rejection, so the campaign disposition counts both as unexpected.
const REJECTING: [&str; 2] = ["sc_e99524a2d85aa6bc", "sc_1666d09bddca0d0d"];
const PROPERTIES: [&str; 6] = [
    "INV-ACCT-001",
    "INV-SOLV-001",
    "INV-ATOM-001",
    "INV-CONS-001",
    "INV-AUTH-001",
    "INV-CUST-001",
];

fn root(path: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn historical(name: &str) -> String {
    fs::read_to_string(root("crates/tokenscope-cli/tests/fixtures/rg1-b3df807").join(name)).unwrap()
}

fn tokenscope(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .args(args)
        .env_remove("RUST_LOG")
        .output()
        .expect("spawn tokenscope");
    (
        out.status.code().expect("exit code"),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The historical declaration for scenarios of `steps` steps, naming this build's lock.
fn replacement(steps: usize) -> Value {
    let mut declaration: Value =
        serde_json::from_str(&historical(&format!("declaration-3-{steps}step.json"))).unwrap();
    let lock = tokenscope_executor::sha256_hex(&fs::read(root("Cargo.lock")).unwrap());
    declaration["runtime"]["dependency_lock_sha256"] = lock.into();
    declaration
}

fn only_dir(path: &Path) -> std::path::PathBuf {
    let mut entries = fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap().path());
    let first = entries.next().expect("one directory");
    assert!(entries.next().is_none());
    first
}

/// Run the core suite with a declaration and return the campaign and its saved text.
fn run(target: &str, declaration: &Path, out: &Path) -> (Value, String) {
    let (_, stdout, stderr) = tokenscope(&[
        "run",
        "--target",
        target,
        "--suite",
        "core",
        "--count",
        "0",
        "--declaration",
        declaration.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(out.exists(), "{stdout}{stderr}");
    let text = fs::read_to_string(only_dir(out).join("campaign.json")).unwrap();
    (serde_json::from_str(&text).unwrap(), text)
}

/// Strict JUnit, assessed inside the declaration's validity window.
fn strict(out: &Path, declaration: &Path) -> (i32, String) {
    let value: Value = serde_json::from_str(&fs::read_to_string(declaration).unwrap()).unwrap();
    let assessed = (value["validity"]["not_before"].as_u64().unwrap() + 1).to_string();
    let id = only_dir(out);
    let (code, stdout, stderr) = tokenscope(&[
        "report",
        id.file_name().unwrap().to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--format",
        "junit",
        "--junit-policy",
        "require-complete-evidence",
        "--declaration",
        declaration.to_str().unwrap(),
        "--assessed-at",
        &assessed,
    ]);
    assert!(code == 0 || code == 1, "{code}: {stderr}");
    (code, stdout)
}

fn property(name: &str, value: &str) -> String {
    format!("<property name=\"tokenscope.{name}\" value=\"{value}\"/>")
}

fn runs_in<'a>(campaign: &'a Value, declaration: &Value) -> Vec<&'a Value> {
    let ids = declaration["scope"]["scenario_ids"].as_array().unwrap();
    campaign["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|run| ids.contains(&run["scenario_id"]))
        .collect()
}

fn ledger(run: &Value) -> &Value {
    &run["trace"]["required_property_evidence"]
}

/// Property identity and definition, without per-run positions.
fn definitions(ledger: &Value) -> Vec<Value> {
    ledger["properties"]
        .as_array()
        .unwrap()
        .iter()
        .map(|property| {
            let mut definition = property.clone();
            definition.as_object_mut().unwrap().remove("positions");
            definition
        })
        .collect()
}

#[test]
fn replacement_scope_accounts_for_every_position_with_a_reason() {
    let dir = tempfile::tempdir().unwrap();
    let (mut held, mut excluded, mut scenarios) = (0, 0, BTreeSet::new());
    let fixtures = fs::read_to_string(root("integration/fixtures/SHA256SUMS")).unwrap();
    for steps in STEPS {
        let declaration = replacement(steps);
        let digest = declaration["target"]["elf_sha256"].as_str().unwrap();
        assert!(fixtures.contains(&format!("{digest}  demo_escrow_corrected.so")));
        let ids: Vec<&str> = declaration["required_properties"]
            .as_array()
            .unwrap()
            .iter()
            .map(|required| required["property"]["property_id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, PROPERTIES);
        let path = dir.path().join(format!("declaration-{steps}.json"));
        fs::write(&path, declaration.to_string()).unwrap();
        let out = dir.path().join(format!("out-{steps}"));
        let (campaign, _) = run(FIXED, &path, &out);
        let old: Value =
            serde_json::from_str(&historical(&format!("campaign-3-{steps}step.json"))).unwrap();
        let declared = runs_in(&campaign, &declaration);
        assert_eq!(
            declared.len(),
            declaration["scope"]["scenario_ids"]
                .as_array()
                .unwrap()
                .len()
        );
        let old_declared = runs_in(&old, &declaration);
        assert_eq!(
            definitions(ledger(declared[0])),
            definitions(ledger(old_declared[0]))
        );
        for run in declared {
            scenarios.insert(run["scenario_id"].as_str().unwrap().to_owned());
            for property in ledger(run)["properties"].as_array().unwrap() {
                let positions = property["positions"].as_array().unwrap();
                assert_eq!(positions.len(), steps);
                for position in positions {
                    let outcome = &position["outcome"];
                    match outcome["status"].as_str().unwrap() {
                        "held" => held += 1,
                        "inapplicable" => {
                            let reason = outcome["reason"].as_str().unwrap_or("");
                            assert!(!reason.trim().is_empty(), "{property}");
                            excluded += 1;
                        }
                        other => panic!("{other}: {property}"),
                    }
                }
            }
        }
        let (code, xml) = strict(&out, &path);
        assert!(
            xml.contains(&property("declared_scope", "satisfied")),
            "{xml}"
        );
        // The scope is satisfied, but the campaign is not accepted, only because of `REJECTING`.
        let not_passed: Vec<&str> = campaign["runs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|run| run["outcome"] != "pass")
            .map(|run| {
                assert_eq!(run["outcome"], "execution_failure", "{run}");
                run["scenario_id"].as_str().unwrap()
            })
            .collect();
        assert_eq!(not_passed, REJECTING);
        assert_eq!(code, 1, "{xml}");
        assert!(
            xml.contains(&property("campaign_disposition", "not_accepted")),
            "{xml}"
        );
    }
    assert_eq!((scenarios.len(), held, excluded), (14, 60, 60));
}

#[test]
fn strict_junit_rejects_the_vulnerable_control() {
    let dir = tempfile::tempdir().unwrap();
    // The same scope retargeted at the vulnerable build of the same escrow.
    let plain = dir.path().join("plain");
    tokenscope(&[
        "run",
        "--target",
        VULNERABLE,
        "--suite",
        "core",
        "--count",
        "0",
        "--out",
        plain.to_str().unwrap(),
    ]);
    let campaign: Value =
        serde_json::from_str(&fs::read_to_string(only_dir(&plain).join("campaign.json")).unwrap())
            .unwrap();
    let fixtures = fs::read_to_string(root("integration/fixtures/SHA256SUMS")).unwrap();
    let elf = fixtures
        .lines()
        .find_map(|line| line.strip_suffix("  demo_escrow_vulnerable.so"))
        .unwrap();
    let programs = &campaign["runs"][0]["trace"]["provenance"]["program_elf_sha256"];
    let program = programs
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, digest)| digest.as_str() == Some(elf))
        .unwrap()
        .0;
    let single: Vec<&Value> = campaign["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|run| {
            run["outcome"] == "invariant_violation"
                && run["scenario"]["actions"]
                    .as_array()
                    .is_some_and(|a| a.len() == 1)
        })
        .map(|run| &run["scenario_id"])
        .collect();
    assert!(!single.is_empty());
    let mut declaration = replacement(1);
    declaration["target"] =
        serde_json::json!({"target_id": VULNERABLE, "program_id": program, "elf_sha256": elf});
    declaration["scope"]["scenario_ids"] = serde_json::json!(single);
    let path = dir.path().join("vulnerable.json");
    fs::write(&path, declaration.to_string()).unwrap();
    let out = dir.path().join("out");
    run(VULNERABLE, &path, &out);
    let (code, xml) = strict(&out, &path);
    assert_eq!(code, 1, "{xml}");
    assert!(
        xml.contains(&property("declared_scope", "violated")),
        "{xml}"
    );
    assert!(
        xml.contains(&property("campaign_disposition", "not_accepted")),
        "{xml}"
    );
}

#[test]
fn historical_evidence_stays_incomplete_and_readable() {
    let dir = tempfile::tempdir().unwrap();
    for steps in STEPS {
        let saved = historical(&format!("campaign-3-{steps}step.json"));
        let campaign: Value = serde_json::from_str(&saved).unwrap();
        let out = dir.path().join(format!("out-{steps}"));
        let id = out.join(campaign["id"].as_str().unwrap());
        fs::create_dir_all(&id).unwrap();
        fs::write(id.join("campaign.json"), &saved).unwrap();
        let path = dir.path().join(format!("declaration-{steps}.json"));
        fs::write(
            &path,
            historical(&format!("declaration-3-{steps}step.json")),
        )
        .unwrap();
        let (code, xml) = strict(&out, &path);
        assert_eq!(code, 1, "{xml}");
        assert!(
            xml.contains(&property("declared_scope", "incomplete")),
            "{xml}"
        );
        assert!(
            xml.contains(&property("campaign_disposition", "not_accepted")),
            "{xml}"
        );
        // Reading it changes nothing and invents no reason.
        let file = id.join("campaign.json");
        let (code, view, stderr) =
            tokenscope(&["view", file.to_str().unwrap(), "--format", "json"]);
        assert_eq!(code, 0, "{stderr}");
        assert!(view.contains(campaign["runs"][0]["scenario_id"].as_str().unwrap()));
        assert_eq!(fs::read_to_string(&file).unwrap(), saved);
    }
}
