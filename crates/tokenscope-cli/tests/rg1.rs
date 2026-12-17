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

/// SHA-256 of every preserved pre-correction file.
const PRESERVED: [(&str, &str); 12] = [
    (
        "campaign-3-1step.json",
        "99a5ab37111e6c9f984ff5f016dd5278f2db1ebdca98e1744e6eab061f16e639",
    ),
    (
        "campaign-3-2step.json",
        "ec1927ada069dbf255cd93e79039233ab37e57963def04231d1da4cff38f87c6",
    ),
    (
        "campaign-3-3step.json",
        "0a4a658c50d0b07f63ca56db016ea0e089838526b705b0a0b781e4f8e5e78885",
    ),
    (
        "declaration-3-1step.json",
        "b83616fb79b85b63ec8a1c09b6138e4a9f11bcdb76652a04215793c2b4136a58",
    ),
    (
        "declaration-3-2step.json",
        "3d75fbf18f9dd88236681de3db5bfa6ac7e28da387245403566bcbd307ec9c05",
    ),
    (
        "declaration-3-3step.json",
        "b5174d6d85db292fe423fd345c26b2c8133c83bfe84380069e97411db88f0c71",
    ),
    (
        "vulnerable-campaign-1step.json",
        "73e3f47ae5eecd29f76e83a28940720e81949d9a0bfea789e4c7bd747dc6cf94",
    ),
    (
        "vulnerable-campaign-2step.json",
        "3f057dda80b3ecf9a8d6d8e6e4cade7a670d27b1d2f5c3392407fa86559d2f21",
    ),
    (
        "vulnerable-campaign-3step.json",
        "4d877ade197cb8b236a337b579fc5e904799172db2a1f3847bbd794980c328fe",
    ),
    (
        "vulnerable-declaration-1step.json",
        "3e13451414257bbff84d7d8bfdc9895fecdb0795f3330ee1549f160425e612da",
    ),
    (
        "vulnerable-declaration-2step.json",
        "2777b9dd9b7f2052fe424c814a4d6baeaa2df37afc21dc2a0640a78c9118d140",
    ),
    (
        "vulnerable-declaration-3step.json",
        "36ededd3794d51c20dc30401cf3204b4d8cee40171a3ca44ecbff4cd4870da9c",
    ),
];
/// SHA-256 of the replacement candidate's declarations in `docs/security/rg1`.
const REISSUED: [(&str, &str); 3] = [
    (
        "declaration-1step.json",
        "694f6eca4240ef651ea3a526a86c16bbfbe98cc872e5615c65b5eb77deb5c4b4",
    ),
    (
        "declaration-2step.json",
        "0736b01777f047d734f61f051810d71c97d9d2467751c6f9568056ae9599b3cf",
    ),
    (
        "declaration-3step.json",
        "f0a2c9cc02f5c2cbbba79af7eda348291ef70663af099a2d326a3dc9f80d2f5d",
    ),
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

fn digest(path: &Path) -> String {
    tokenscope_executor::sha256_hex(&fs::read(path).unwrap())
}

#[test]
fn preserved_and_reissued_files_match_their_checksums() {
    let preserved = root("crates/tokenscope-cli/tests/fixtures/rg1-b3df807");
    assert_eq!(fs::read_dir(&preserved).unwrap().count(), PRESERVED.len());
    for (name, expected) in PRESERVED {
        assert_eq!(digest(&preserved.join(name)), expected, "{name}");
    }
    for (name, expected) in REISSUED {
        assert_eq!(
            digest(&root("docs/security/rg1").join(name)),
            expected,
            "{name}"
        );
    }
}

#[test]
fn reissued_declarations_change_only_the_lock_digest() {
    for steps in STEPS {
        let old: Value =
            serde_json::from_str(&historical(&format!("declaration-3-{steps}step.json"))).unwrap();
        let path = root(&format!("docs/security/rg1/declaration-{steps}step.json"));
        let mut new: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let lock = &mut new["runtime"]["dependency_lock_sha256"];
        assert_ne!(*lock, old["runtime"]["dependency_lock_sha256"]);
        *lock = old["runtime"]["dependency_lock_sha256"].clone();
        assert_eq!(new, old, "{steps}");
    }
}

/// `(scenario, property, step, status)` for every declared position.
fn statuses(campaign: &Value, declaration: &Value) -> Vec<(String, String, u64, String)> {
    let mut all = Vec::new();
    for run in runs_in(campaign, declaration) {
        for property in ledger(run)["properties"].as_array().unwrap() {
            for position in property["positions"].as_array().unwrap() {
                all.push((
                    run["scenario_id"].as_str().unwrap().to_owned(),
                    property["property_id"].as_str().unwrap().to_owned(),
                    position["step_index"].as_u64().unwrap(),
                    position["outcome"]["status"].as_str().unwrap().to_owned(),
                ));
            }
        }
    }
    all
}

/// The vulnerable control under the same scope, against what the pre-correction build recorded.
#[test]
fn strict_junit_rejects_the_vulnerable_control() {
    let dir = tempfile::tempdir().unwrap();
    let lock = tokenscope_executor::sha256_hex(&fs::read(root("Cargo.lock")).unwrap());
    let fixtures = fs::read_to_string(root("integration/fixtures/SHA256SUMS")).unwrap();
    let (mut scenarios, mut held, mut violated, mut inapplicable) = (BTreeSet::new(), 0, 0, 0);
    for steps in STEPS {
        let name = format!("vulnerable-declaration-{steps}step.json");
        let mut declaration: Value = serde_json::from_str(&historical(&name)).unwrap();
        declaration["runtime"]["dependency_lock_sha256"] = lock.clone().into();
        let elf = declaration["target"]["elf_sha256"].as_str().unwrap();
        assert!(fixtures.contains(&format!("{elf}  demo_escrow_vulnerable.so")));
        let path = dir.path().join(&name);
        fs::write(&path, declaration.to_string()).unwrap();
        let out = dir.path().join(format!("out-{steps}"));
        let (campaign, _) = run(VULNERABLE, &path, &out);
        let old: Value = serde_json::from_str(&historical(&format!(
            "vulnerable-campaign-{steps}step.json"
        )))
        .unwrap();
        let now = statuses(&campaign, &declaration);
        assert_eq!(now, statuses(&old, &declaration));
        for (scenario, _, _, status) in now {
            scenarios.insert(scenario);
            match status.as_str() {
                "held" => held += 1,
                "violated" => violated += 1,
                "inapplicable" => inapplicable += 1,
                other => panic!("{other}"),
            }
        }
        for run in runs_in(&campaign, &declaration) {
            for property in ledger(run)["properties"].as_array().unwrap() {
                for position in property["positions"].as_array().unwrap() {
                    let outcome = &position["outcome"];
                    if outcome["status"] == "inapplicable" {
                        assert!(outcome["reason"].as_str().is_some_and(|r| !r.is_empty()));
                    }
                }
            }
        }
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
    assert_eq!(
        (scenarios.len(), held, violated, inapplicable),
        (14, 42, 18, 60)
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
