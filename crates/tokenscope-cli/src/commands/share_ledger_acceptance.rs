use std::{fs, num::NonZeroUsize, sync::atomic::AtomicBool};

use tokenscope_core::{
    Engine, GenericBatchSpec,
    corpus::{Corpus, replay_case},
};
use tokenscope_invariants::Verdict;
use tokenscope_model::{
    Action, Campaign, CorpusCase, Expectation, Finding, OutcomeClass, Scenario,
};
use tokenscope_report::{Report, render_json, write_artifacts};
use tokenscope_shrinker::ShrinkConfig;

use super::generic_guided_scenarios;

const SHARE_LEDGER_FAULTY: &str = "demo-share-ledger-faulty";
const SHARE_LEDGER_CORRECTED: &str = "demo-share-ledger-corrected";
const SHARE_REPORT_ID: &str = "INV-SHARE-REPORT-001";
const SHARES_TO_RECORD: u8 = 7;
const SHARE_LEDGER_SEED: u64 = 29;

fn share_delta(step: &tokenscope_model::StepRecord, account: &str) -> Option<i128> {
    step.observation
        .as_ref()?
        .value_flows
        .iter()
        .find(|flow| {
            flow.account == account && flow.kind == "shares" && flow.asset == "fixture_shares"
        })
        .map(|flow| flow.delta)
}

struct ShareReportInvariant;

impl tokenscope_core::Invariant for ShareReportInvariant {
    fn def(&self) -> tokenscope_core::InvariantDef {
        tokenscope_core::InvariantDef {
            id: SHARE_REPORT_ID,
            name: "Reported shares match issued shares",
            description: "A successful recording call reports exactly the shares it issues.",
            preconditions: &["share ledger recording step succeeded and both flows were observed"],
            expected: "reported share delta equals issued share delta",
            exceptions: &[],
            level: tokenscope_invariants::InvariantLevel::Custom,
        }
    }

    fn is_applicable(&self, trace: &tokenscope_model::ExecutionTrace) -> bool {
        matches!(
            trace.target.as_str(),
            SHARE_LEDGER_FAULTY | SHARE_LEDGER_CORRECTED
        ) && trace.observation_model == tokenscope_model::ObservationModel::Generic
    }

    fn evaluate(&self, step: &tokenscope_model::StepRecord) -> tokenscope_invariants::Verdict {
        use tokenscope_invariants::Verdict;
        if step.status != tokenscope_model::StepStatus::Ok {
            return Verdict::NotApplicable;
        }
        match (
            share_delta(step, "issued_shares"),
            share_delta(step, "reported_shares"),
        ) {
            (Some(issued), Some(reported)) if issued == reported => Verdict::Held,
            (Some(issued), Some(reported)) => Verdict::Violated {
                observed: format!("issued {issued} shares and reported {reported}"),
            },
            _ => Verdict::NotApplicable,
        }
    }
}

fn share_ledger_scenario(target: &str, name: String, actions: Vec<Action>) -> Scenario {
    Scenario {
        schema_version: tokenscope_model::SCHEMA_VERSION,
        name,
        seed: SHARE_LEDGER_SEED,
        target: target.into(),
        mint: tokenscope_model::MintSpec {
            decimals: 0,
            transfer_fee: None,
        },
        extensions: vec![],
        initial_balance: 0,
        actions,
    }
}

fn share_ledger_spec(target: &str, elf_name: &str) -> GenericBatchSpec {
    use tokenscope_adapter::{
        AccountSetupSpec, GenericSbfConfig, SbfAccountMetaSpec, SbfCallSpec, U64FieldSpec,
        default_program_dir,
    };

    let counters = ["issued_shares", "reported_shares"];
    GenericBatchSpec {
        config: GenericSbfConfig {
            target_id: target.into(),
            program_id: None,
            elf_path: default_program_dir().join(elf_name),
            extra_programs: vec![],
            mints: vec![],
            accounts: counters
                .into_iter()
                .map(|name| AccountSetupSpec {
                    label: name.into(),
                    kind: "program_owned".into(),
                    role: "protocol".into(),
                    owner_label: Some("target".into()),
                    space: Some(8),
                    u64_fields: vec![U64FieldSpec {
                        name: name.into(),
                        offset: 0,
                        kind: "shares".into(),
                        asset: Some("fixture_shares".into()),
                    }],
                    pubkey: None,
                    mint: None,
                    associated: false,
                    initial_amount: None,
                    lamports: None,
                    data_hex: None,
                    pda_seeds: vec![],
                    pda_program_label: None,
                    authority_offsets: vec![],
                })
                .collect(),
            setup_calls: vec![],
        },
        scenario: Some(share_ledger_scenario(
            target,
            format!("{target}-recording-sequence"),
            vec![Action::generic(0), Action::generic(0), Action::generic(1)],
        )),
        calls: ["record_plain", "record_adjusted"]
            .into_iter()
            .enumerate()
            .map(|(slot, name)| SbfCallSpec {
                program_label: None,
                data_hex: format!("{slot:02x}{SHARES_TO_RECORD:02x}"),
                accounts: counters
                    .into_iter()
                    .map(|label| SbfAccountMetaSpec {
                        label: label.into(),
                        pubkey: None,
                        is_signer: false,
                        is_writable: true,
                    })
                    .collect(),
                caller_label: Some("payer".into()),
                caller_role: Some("operator".into()),
                fn_name: Some(name.into()),
            })
            .collect(),
        checks: vec![],
    }
}

fn share_ledger_specs() -> [GenericBatchSpec; 2] {
    [
        (SHARE_LEDGER_FAULTY, "demo_share_ledger_faulty.so"),
        (SHARE_LEDGER_CORRECTED, "demo_share_ledger_corrected.so"),
    ]
    .map(|(target, elf)| share_ledger_spec(target, elf))
}

fn share_ledger_engine(specs: [GenericBatchSpec; 2]) -> Engine {
    let mut engine = Engine::new();
    for spec in specs {
        engine.register_sbf_target(spec);
    }
    engine.register_invariant(ShareReportInvariant);
    engine
}

#[test]
fn share_ledger_sbf_fixture_distinguishes_faulty_and_corrected_records() {
    let engine = share_ledger_engine(share_ledger_specs());
    let scenario = |target: &str, slot| {
        share_ledger_scenario(
            target,
            format!("{target}-slot-{slot}"),
            vec![Action::generic(slot)],
        )
    };

    let amount = i128::from(SHARES_TO_RECORD);
    for (target, slot, reported, outcome) in [
        (
            SHARE_LEDGER_FAULTY,
            1,
            amount + 1,
            OutcomeClass::InvariantViolation,
        ),
        (SHARE_LEDGER_CORRECTED, 1, amount, OutcomeClass::Pass),
        (SHARE_LEDGER_FAULTY, 0, amount, OutcomeClass::Pass),
    ] {
        let run = engine.run_scenario(&scenario(target, slot));
        assert_eq!(run.outcome, outcome, "{run:#?}");
        let trace = run.trace.as_ref().expect("share ledger trace");
        let [step] = trace.steps.as_slice() else {
            panic!("expected one recording step")
        };
        assert_eq!(step.status, tokenscope_model::StepStatus::Ok);
        assert_eq!(share_delta(step, "issued_shares"), Some(amount));
        assert_eq!(share_delta(step, "reported_shares"), Some(reported));

        let verdict = engine
            .registry()
            .evaluate(trace)
            .into_iter()
            .find(|evaluation| {
                evaluation.invariant_id == SHARE_REPORT_ID && evaluation.step_index == 0
            })
            .expect("registered share report verdict")
            .verdict;
        if outcome == OutcomeClass::InvariantViolation {
            assert!(matches!(verdict, Verdict::Violated { .. }));
            assert_eq!(
                run.findings
                    .iter()
                    .map(|finding| finding.invariant_id.as_str())
                    .collect::<Vec<_>>(),
                [SHARE_REPORT_ID]
            );
        } else {
            assert_eq!(verdict, Verdict::Held);
            assert!(run.findings.is_empty());
        }
    }

    let invalid = engine.run_scenario(&scenario(SHARE_LEDGER_FAULTY, 2));
    assert_eq!(invalid.outcome, OutcomeClass::SetupError, "{invalid:#?}");
    assert!(invalid.trace.is_none());
    assert!(invalid.findings.is_empty());
}

fn seeded_share_campaign(engine: &Engine, spec: &GenericBatchSpec) -> Campaign {
    let target = &spec.config.target_id;
    let generate = || {
        generic_guided_scenarios(
            spec.scenario.clone().unwrap(),
            &[],
            spec.calls.len(),
            SHARE_LEDGER_SEED,
            2,
        )
    };
    let scenarios = generate();
    let mut lengths: Vec<_> = scenarios
        .iter()
        .map(|scenario| scenario.actions.len())
        .collect();
    lengths.sort_unstable();
    assert_eq!(lengths, [1, 2, 3]);
    let serial = engine.run_campaign(target, SHARE_LEDGER_SEED, &scenarios);
    let repeat = engine.run_campaign(target, SHARE_LEDGER_SEED, &generate());
    assert_eq!(repeat.to_json(), serial.to_json());
    let parallel = engine
        .run_campaign_parallel(
            target,
            SHARE_LEDGER_SEED,
            &scenarios,
            NonZeroUsize::new(2).unwrap(),
            &AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(parallel.to_json(), serial.to_json());
    assert_eq!(render_json(&parallel), render_json(&serial));

    let program = tokenscope_executor::derive_address(&format!("program/{target}"));
    let elf_sha256 = tokenscope_executor::sha256_hex(&fs::read(&spec.config.elf_path).unwrap());
    for run in &serial.runs {
        let trace = run
            .trace
            .as_ref()
            .expect("seeded recording must execute in SBF");
        let provenance = trace.provenance.as_ref().expect("fixture ELF provenance");
        assert_eq!(
            provenance.program_elf_sha256[&program.to_string()],
            elf_sha256
        );
        let verdicts: Vec<_> = engine
            .registry()
            .evaluate(trace)
            .into_iter()
            .filter(|evaluation| evaluation.invariant_id == SHARE_REPORT_ID)
            .collect();
        assert_eq!(verdicts.len(), run.scenario.actions.len());
        for (index, evaluation) in verdicts.into_iter().enumerate() {
            assert_eq!(evaluation.step_index, index);
            let step = &trace.steps[index];
            assert_eq!(step.status, tokenscope_model::StepStatus::Ok);
            let amount = i128::from(SHARES_TO_RECORD);
            assert_eq!(share_delta(step, "issued_shares"), Some(amount));
            if target == SHARE_LEDGER_FAULTY && step.action == Action::generic(1) {
                assert!(matches!(evaluation.verdict, Verdict::Violated { .. }));
                assert_eq!(share_delta(step, "reported_shares"), Some(amount + 1));
            } else {
                assert_eq!(evaluation.verdict, Verdict::Held);
                assert_eq!(share_delta(step, "reported_shares"), Some(amount));
            }
        }
    }
    serial
}

#[test]
fn share_ledger_seeded_campaign_artifacts_replay_and_minimize() {
    let specs = share_ledger_specs();
    let engine = share_ledger_engine(specs.clone());
    let [faulty, corrected] = specs
        .each_ref()
        .map(|spec| seeded_share_campaign(&engine, spec));
    assert_eq!(faulty.totals().passed, 2);
    assert_eq!(faulty.totals().invariant_violations, 1);
    assert_eq!(corrected.totals().passed, 3);
    assert!(corrected.findings().next().is_none());

    let [original] = faulty.runs[0].findings.as_slice() else {
        panic!("expected one finding from the full recording sequence");
    };
    assert_eq!(original.invariant_id, SHARE_REPORT_ID);
    for (label, delta) in [
        ("issued_shares:shares", SHARES_TO_RECORD),
        ("reported_shares:shares", SHARES_TO_RECORD + 1),
    ] {
        let evidence = original
            .deltas
            .iter()
            .find(|evidence| evidence.label == label)
            .unwrap();
        assert_eq!(evidence.before, u64::from(SHARES_TO_RECORD) * 2);
        assert_eq!(evidence.after, evidence.before + u64::from(delta));
    }

    let temp = tempfile::tempdir().unwrap();
    let artifacts = write_artifacts(&faulty, temp.path()).unwrap();
    let saved_campaign =
        Campaign::from_json(&fs::read_to_string(artifacts.campaign).unwrap()).unwrap();
    assert_eq!(saved_campaign, faulty);
    let report = Report::from_json(&fs::read_to_string(artifacts.report_json).unwrap()).unwrap();
    assert_eq!(report.schema_version, 1);
    assert_eq!(
        report.runs[0].finding_ids.as_slice(),
        std::slice::from_ref(&original.id)
    );
    assert_eq!(
        report.runs[0].provenance,
        faulty.runs[0].trace.as_ref().unwrap().provenance
    );
    assert_eq!(report.findings.as_slice(), std::slice::from_ref(original));

    let [finding_path] = artifacts.findings.as_slice() else {
        panic!("expected one saved share-report finding");
    };
    let finding = Finding::from_json(&fs::read_to_string(finding_path).unwrap()).unwrap();
    assert_eq!(&finding, original);
    let replay = engine.replay_finding(&finding);
    assert!(replay.reproduced);
    assert_eq!(replay.run, saved_campaign.runs[0]);

    let (minimized, shrink) = engine.minimize(&finding, ShrinkConfig::default()).unwrap();
    assert!(shrink.accepted > 0);
    let scenario = minimized
        .minimized
        .expect("shorter share ledger reproduction");
    assert_eq!(original.reproduction.scenario.actions.len(), 3);
    assert_eq!(scenario.actions, [Action::generic(1)]);

    let expected = Expectation {
        outcome: OutcomeClass::InvariantViolation,
        violated: vec![SHARE_REPORT_ID.into()],
    };
    let case = CorpusCase::new(
        "share ledger adjusted reporting",
        scenario,
        expected.clone(),
    );
    let corpus_dir = temp.path().join("corpus");
    Corpus::open(&corpus_dir).add(&case).unwrap();
    let reopened = Corpus::open(&corpus_dir).get(&case.id).unwrap();
    assert_eq!(reopened, case);
    let reproduced = replay_case(&share_ledger_engine(specs), &reopened);
    assert!(reproduced.ok);
    assert_eq!(reproduced.actual, expected);
}
