//! `tokenscope capabilities`: the Framework's invocation graph, economic checks and runtime comparison, as the Framework's
//! versioned views. The rules live in `tokenscope_model::surface`; this module reads a file or flags and prints what that
//! API returns. Nothing here runs a program or opens a connection.

use std::{
    io::Write,
    path::{Path, PathBuf},
};

use clap::{Subcommand, ValueEnum};
use serde_json::Value;
use tokenscope_model::{
    Campaign, ObservedProgramInvocation,
    accounting::Reconciliation,
    campaign_analysis::{
        CampaignCoverage, DifferentialComparison, SESSION_CHAIN_SCHEMA, STATEFUL_CHAIN_SCHEMA,
        SessionChain, StatefulChain,
    },
    economic::{EconomicModelDeclaration, ModelCheck, examples},
    invocation_graph::InvocationGraph,
    runtime_identity::RuntimeIdentity,
    surface::{
        ECONOMIC_CHECKS_SCHEMA, EconomicReport, INVOCATION_GRAPH_SCHEMA, RUNTIME_COMPARISON_SCHEMA,
        RuntimeComparisonReport, invocation_graph_json, render_invocation_graph,
    },
};

use crate::{EXIT_OK, EXIT_VIOLATIONS, commands::CliError};

/// Largest input file read.
const MAX_INPUT: u64 = 8 * 1024 * 1024;

/// Output format.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum CapabilityFormat {
    /// Human-readable text.
    Text,
    /// The versioned JSON document.
    Json,
}

/// Built-in synthetic economic models.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum EconomicModel {
    /// A reserve ledger with a rounded-up withdrawal fee and exact reconciliation.
    ReserveLedger,
    /// A share vault with floor rounding and conserved share supply.
    ShareVault,
}

/// `capabilities` subcommands.
#[derive(Debug, Subcommand)]
pub enum CapabilitiesCommand {
    /// Invocation graph (calls between programs, with privilege evidence) from a saved graph JSON.
    Graph {
        /// An invocation graph JSON, a saved `tokenscope.invocation-graph` document, or the JSON that `sbf-run` prints.
        file: PathBuf,
        /// For `sbf-run` output: which step (1-based). The graph is built from that step's observed invocations; signer
        /// and writable evidence is not recorded there, so it shows as not observed.
        #[arg(long, default_value_t = 1)]
        step: usize,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
    /// Economic assurance checks of a synthetic model against the observations given. A check with no
    /// observation is `unavailable`, never `held`. Exit 1 if any check is violated.
    Economic {
        /// The synthetic model to check.
        #[arg(long, value_enum)]
        model: EconomicModel,
        /// Withdrawal fee in basis points (reserve ledger only).
        #[arg(long, default_value_t = 0)]
        fee_bps: u16,
        /// Observed vault assets. Needs --liabilities.
        #[arg(long, requires = "liabilities")]
        assets: Option<u128>,
        /// Observed liabilities.
        #[arg(long, requires = "assets")]
        liabilities: Option<u128>,
        /// Observed protocol fees retained.
        #[arg(long, default_value_t = 0)]
        protocol_fees: u128,
        /// Withdrawal amount to check the fee for. Needs --observed-fee.
        #[arg(long, requires = "observed_fee")]
        fee_amount: Option<u128>,
        /// The fee that was observed.
        #[arg(long, requires = "fee_amount")]
        observed_fee: Option<u128>,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
    /// Observed coverage of a saved campaign: unique program locations reached. Never a percentage; where the
    /// campaign did not record coverage it says `unavailable`.
    Coverage {
        /// A saved `campaign.json`.
        campaign: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
    /// Reproducible differential comparison of two saved campaigns (left, then right). Executes nothing.
    Differential {
        /// Left `campaign.json`.
        left: PathBuf,
        /// Right `campaign.json`.
        right: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
    /// A saved stateful chain document (see `tokenscope chain` to run one).
    Chain {
        /// A `tokenscope.stateful-chain` JSON document.
        file: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
    /// A saved session chain: links run in one persistent harness, with the state digests that prove the carry.
    Session {
        /// A `tokenscope.session-chain` JSON document.
        file: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
    /// A saved isolated-worker run: which scenarios completed, were interrupted or never started, the limits asked for
    /// and whether each was enforced, unsupported or failed.
    Workers {
        /// A `tokenscope.worker-run` JSON document (written by an incomplete `run --workers`).
        file: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
    /// One case recorded on two runtimes. Different versions or locks are `incomparable` and no parity is stated.
    Runtimes {
        /// JSON with `case`, `left` and `right`, each `{ "runtime": <identity>, "outcome": <text> }`.
        file: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
}

fn usage(why: impl Into<String>) -> CliError {
    CliError::Usage(why.into())
}

fn read_json(path: &Path) -> Result<Value, CliError> {
    let fail = |why: String| usage(format!("{}: {why}", path.display()));
    let size = std::fs::metadata(path)
        .map_err(|e| fail(e.to_string()))?
        .len();
    if size > MAX_INPUT {
        return Err(fail(format!("larger than {MAX_INPUT} bytes")));
    }
    let bytes = std::fs::read(path).map_err(|e| fail(e.to_string()))?;
    serde_json::from_slice(&bytes).map_err(|e| fail(e.to_string()))
}

/// Where a document came from, for error messages: a file path or a request body.
fn label(path: &Path) -> String {
    path.display().to_string()
}

/// A saved view document names its schema; a plain structure does not. A wrong schema or version is refused.
fn check_schema(value: &Value, expected: &str, label: &str) -> Result<(), CliError> {
    match value.get("schema").and_then(Value::as_str) {
        None => Ok(()),
        Some(s) if s == expected && value["schema_version"] == 1 => Ok(()),
        Some(s) => Err(usage(format!(
            "{label}: schema `{s}` version {} is not `{expected}` version 1",
            value["schema_version"]
        ))),
    }
}

fn emit(
    format: CapabilityFormat,
    json: String,
    text: String,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    match format {
        CapabilityFormat::Json => writeln!(out, "{}", json.trim_end())?,
        CapabilityFormat::Text => write!(out, "{text}")?,
    }
    Ok(())
}

pub(crate) fn run(command: CapabilitiesCommand, out: &mut dyn Write) -> Result<i32, CliError> {
    match command {
        CapabilitiesCommand::Graph { file, step, format } => {
            let (json, text) = graph_views(&file, step)?;
            emit(format, json, text, out)?;
            Ok(EXIT_OK)
        }
        CapabilitiesCommand::Economic {
            model,
            fee_bps,
            assets,
            liabilities,
            protocol_fees,
            fee_amount,
            observed_fee,
            format,
        } => {
            let declaration: EconomicModelDeclaration = match model {
                EconomicModel::ReserveLedger => examples::reserve_ledger(fee_bps),
                EconomicModel::ShareVault => {
                    if fee_bps != 0 {
                        return Err(usage("--fee-bps applies to the reserve ledger only"));
                    }
                    examples::share_vault()
                }
            };
            let reconciliation = match (assets, liabilities) {
                (Some(a), Some(l)) => Some(Reconciliation {
                    assets: a,
                    liabilities: l,
                    protocol_fees,
                    surplus: i128::try_from(a)
                        .ok()
                        .zip(i128::try_from(l).ok())
                        .zip(i128::try_from(protocol_fees).ok())
                        .map(|((a, l), f)| a - l - f)
                        .ok_or_else(|| usage("an amount is too large"))?,
                }),
                _ => None,
            };
            let mut checks: Vec<ModelCheck> = vec![declaration.check_accounting(reconciliation)];
            if let Some(amount) = fee_amount {
                checks.push(declaration.check_fee(amount, observed_fee));
            }
            let report = EconomicReport {
                declaration: &declaration,
                checks: &checks,
            };
            emit(format, report.to_json(), report.render(), out)?;
            Ok(if report.overall() == "violated" {
                EXIT_VIOLATIONS
            } else {
                EXIT_OK
            })
        }
        CapabilitiesCommand::Coverage { campaign, format } => {
            let (json, text) = coverage_views(&campaign)?;
            emit(format, json, text, out)?;
            Ok(EXIT_OK)
        }
        CapabilitiesCommand::Differential {
            left,
            right,
            format,
        } => {
            let (json, text) = differential_views(&left, &right)?;
            emit(format, json, text, out)?;
            Ok(EXIT_OK)
        }
        CapabilitiesCommand::Chain { file, format } => {
            let (json, text) = chain_views(&file)?;
            emit(format, json, text, out)?;
            Ok(EXIT_OK)
        }
        CapabilitiesCommand::Session { file, format } => {
            let (json, text) = session_views_of(&read_json(&file)?, &label(&file))?;
            emit(format, json, text, out)?;
            Ok(EXIT_OK)
        }
        CapabilitiesCommand::Workers { file, format } => {
            let text = tokenscope_core::read_document(&file)
                .map_err(|e| usage(format!("{}: {e}", file.display())))?;
            let (json, text) = workers_views_of(&text, &label(&file))?;
            emit(format, json, text, out)?;
            Ok(EXIT_OK)
        }
        CapabilitiesCommand::Runtimes { file, format } => {
            let (json, text) = runtime_views(&file)?;
            emit(format, json, text, out)?;
            Ok(EXIT_OK)
        }
    }
}

/// JSON and text views of a saved session chain, after checking that its id matches its content.
pub(crate) fn session_views_of(value: &Value, label: &str) -> Result<(String, String), CliError> {
    check_schema(value, SESSION_CHAIN_SCHEMA, label)?;
    let bad = |why: String| usage(format!("{label}: not a session chain: {why}"));
    let links = serde_json::from_value(value["links"].clone()).map_err(|e| bad(e.to_string()))?;
    let stopped =
        serde_json::from_value(value["stopped"].clone()).map_err(|e| bad(e.to_string()))?;
    let chain = SessionChain::new(links, stopped);
    if value["chain_id"] != chain.id.as_str() {
        return Err(bad(format!(
            "its id {} does not match its content ({})",
            value["chain_id"], chain.id
        )));
    }
    Ok((chain.to_json(), chain.render()))
}

/// JSON and text views of a saved worker run. The reader refuses a wrong schema, version or inconsistent counts.
pub(crate) fn workers_views_of(text: &str, label: &str) -> Result<(String, String), CliError> {
    let run = tokenscope_core::isolated::WorkerRun::parse(text)
        .map_err(|e| usage(format!("{label}: {e}")))?;
    Ok((run.to_json(), run.render()))
}

/// JSON and text views of the observed coverage of a saved campaign.
pub(crate) fn coverage_views(campaign: &Path) -> Result<(String, String), CliError> {
    let report = CampaignCoverage::from_campaign(&load_campaign(campaign)?);
    Ok((report.to_json(), report.render()))
}

/// JSON and text views of the differential comparison of two saved campaigns.
pub(crate) fn differential_views(left: &Path, right: &Path) -> Result<(String, String), CliError> {
    let report = DifferentialComparison::compare(&load_campaign(left)?, &load_campaign(right)?);
    Ok((report.to_json(), report.render()))
}

/// JSON and text views of a saved stateful chain, after checking that its id matches its content.
pub(crate) fn chain_views(file: &Path) -> Result<(String, String), CliError> {
    chain_views_of(&read_json(file)?, &label(file))
}

/// As [`chain_views`], for a document already in memory.
pub(crate) fn chain_views_of(value: &Value, label: &str) -> Result<(String, String), CliError> {
    check_schema(value, STATEFUL_CHAIN_SCHEMA, label)?;
    let bad = |why: String| usage(format!("{label}: not a stateful chain: {why}"));
    let links = serde_json::from_value(value["links"].clone()).map_err(|e| bad(e.to_string()))?;
    let stopped =
        serde_json::from_value(value["stopped"].clone()).map_err(|e| bad(e.to_string()))?;
    let chain = StatefulChain::new(links, stopped);
    // The id derives from the links and the stop reason: a document edited after it was written does not match.
    if value["chain_id"] != chain.id.as_str() {
        return Err(bad(format!(
            "its id {} does not match its content ({})",
            value["chain_id"], chain.id
        )));
    }
    Ok((chain.to_json(), chain.render()))
}

fn load_campaign(path: &Path) -> Result<Campaign, CliError> {
    let text = tokenscope_core::read_document(path)
        .map_err(|e| usage(format!("{}: {e}", path.display())))?;
    campaign_of(&text, &label(path))
}

/// A campaign from its JSON text; `label` names the source in the error.
pub(crate) fn campaign_of(text: &str, label: &str) -> Result<Campaign, CliError> {
    Campaign::from_json(text).map_err(|e| usage(format!("{label}: {e}")))
}

/// JSON and text views of a saved invocation graph.
pub(crate) fn graph_views(file: &Path, step: usize) -> Result<(String, String), CliError> {
    graph_views_of(read_json(file)?, &label(file), step)
}

/// As [`graph_views`], for a document already in memory.
pub(crate) fn graph_views_of(
    value: Value,
    label: &str,
    step: usize,
) -> Result<(String, String), CliError> {
    check_schema(&value, INVOCATION_GRAPH_SCHEMA, label)?;
    if let Some(steps) = value.get("steps").and_then(Value::as_array) {
        // `sbf-run` output: build the graph from one step's observed invocations.
        let count = steps.len();
        let chosen = step
            .checked_sub(1)
            .and_then(|i| steps.get(i))
            .ok_or_else(|| {
                usage(format!(
                    "{label}: step {step} does not exist; there are {count}"
                ))
            })?;
        let calls: Vec<ObservedProgramInvocation> = serde_json::from_value(
            chosen
                .get("invocations")
                .cloned()
                .unwrap_or(Value::Array(Vec::new())),
        )
        .map_err(|e| usage(format!("{label}: step {step} invocations: {e}")))?;
        let graph = InvocationGraph::from_invocations(&calls, &[]);
        return Ok((
            invocation_graph_json(&graph),
            render_invocation_graph(&graph),
        ));
    }
    let graph: InvocationGraph = serde_json::from_value(value)
        .map_err(|e| usage(format!("{label}: not an invocation graph: {e}")))?;
    Ok((
        invocation_graph_json(&graph),
        render_invocation_graph(&graph),
    ))
}

/// JSON and text views of a saved two-runtime comparison.
pub(crate) fn runtime_views(file: &Path) -> Result<(String, String), CliError> {
    runtime_views_of(&read_json(file)?, &label(file))
}

/// As [`runtime_views`], for a document already in memory.
pub(crate) fn runtime_views_of(value: &Value, label: &str) -> Result<(String, String), CliError> {
    check_schema(value, RUNTIME_COMPARISON_SCHEMA, label)?;
    let side = |name: &str| -> Result<(RuntimeIdentity, String), CliError> {
        let s = value
            .get(name)
            .ok_or_else(|| usage(format!("{label}: `{name}` is missing")))?;
        let runtime: RuntimeIdentity = serde_json::from_value(s["runtime"].clone())
            .map_err(|e| usage(format!("{label}: `{name}.runtime`: {e}")))?;
        let outcome = s["outcome"]
            .as_str()
            .ok_or_else(|| usage(format!("{label}: `{name}.outcome` is not text")))?
            .to_owned();
        Ok((runtime, outcome))
    };
    let case = value["case"]
        .as_str()
        .ok_or_else(|| usage(format!("{label}: `case` is not text")))?
        .to_owned();
    let (left, left_outcome) = side("left")?;
    let (right, right_outcome) = side("right")?;
    let report = RuntimeComparisonReport {
        case: &case,
        left: (&left, &left_outcome),
        right: (&right, &right_outcome),
    };
    Ok((report.to_json(), report.render()))
}

/// The schema identifiers, for the documentation and for tests.
pub const SCHEMAS: [&str; 3] = [
    INVOCATION_GRAPH_SCHEMA,
    ECONOMIC_CHECKS_SCHEMA,
    RUNTIME_COMPARISON_SCHEMA,
];

/// `tokenscope chain`: run an ordered chain of scenarios over one or more targets, each link starting from the depositor
/// balance the previous link ended with. Each link runs in a fresh harness: only that balance is carried, and the record
/// says so. Executes locally and writes the chain document only if `--out` is given.
pub(crate) fn run_chain_command(
    steps: &[String],
    format: CapabilityFormat,
    out_file: Option<&Path>,
    out: &mut dyn Write,
) -> Result<i32, CliError> {
    use tokenscope_core::{
        Engine,
        chain::{ChainStep, run_chain},
    };
    let mut plan = Vec::new();
    for step in steps {
        let (target, name) = step
            .split_once(':')
            .filter(|(t, n)| !t.is_empty() && !n.is_empty())
            .ok_or_else(|| usage(format!("`{step}` is not TARGET:SCENARIO")))?;
        let scenario = tokenscope_scenarios::builtin_suite(target)
            .into_iter()
            .find(|s| s.name == name)
            .ok_or_else(|| {
                usage(format!(
                    "no built-in scenario `{name}` for target `{target}` (see `tokenscope scenarios --target {target}`)"
                ))
            })?;
        plan.push(ChainStep {
            target: target.to_owned(),
            scenario,
        });
    }
    let engine = Engine::new();
    let outcome = run_chain(&engine, &plan);
    if let Some(path) = out_file {
        if path.exists() {
            return Err(usage(format!(
                "{} exists; it is not overwritten",
                path.display()
            )));
        }
        std::fs::write(path, outcome.chain.to_json())
            .map_err(|e| CliError::Setup(format!("{}: {e}", path.display())))?;
    }
    emit(format, outcome.chain.to_json(), outcome.chain.render(), out)?;
    Ok(if outcome.chain.stopped.is_some() {
        EXIT_VIOLATIONS
    } else {
        EXIT_OK
    })
}
