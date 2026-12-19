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
    ObservedProgramInvocation,
    accounting::Reconciliation,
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

/// A saved view document names its schema; a plain structure does not. A wrong schema or version is refused.
fn check_schema(value: &Value, expected: &str, path: &Path) -> Result<(), CliError> {
    match value.get("schema").and_then(Value::as_str) {
        None => Ok(()),
        Some(s) if s == expected && value["schema_version"] == 1 => Ok(()),
        Some(s) => Err(usage(format!(
            "{}: schema `{s}` version {} is not `{expected}` version 1",
            path.display(),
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
        CapabilitiesCommand::Runtimes { file, format } => {
            let (json, text) = runtime_views(&file)?;
            emit(format, json, text, out)?;
            Ok(EXIT_OK)
        }
    }
}

/// JSON and text views of a saved invocation graph.
pub(crate) fn graph_views(file: &Path, step: usize) -> Result<(String, String), CliError> {
    let value = read_json(file)?;
    check_schema(&value, INVOCATION_GRAPH_SCHEMA, file)?;
    if let Some(steps) = value.get("steps").and_then(Value::as_array) {
        // `sbf-run` output: build the graph from one step's observed invocations.
        let count = steps.len();
        let chosen = step
            .checked_sub(1)
            .and_then(|i| steps.get(i))
            .ok_or_else(|| {
                usage(format!(
                    "{}: step {step} does not exist; there are {count}",
                    file.display()
                ))
            })?;
        let calls: Vec<ObservedProgramInvocation> = serde_json::from_value(
            chosen
                .get("invocations")
                .cloned()
                .unwrap_or(Value::Array(Vec::new())),
        )
        .map_err(|e| usage(format!("{}: step {step} invocations: {e}", file.display())))?;
        let graph = InvocationGraph::from_invocations(&calls, &[]);
        return Ok((
            invocation_graph_json(&graph),
            render_invocation_graph(&graph),
        ));
    }
    let graph: InvocationGraph = serde_json::from_value(value)
        .map_err(|e| usage(format!("{}: not an invocation graph: {e}", file.display())))?;
    Ok((
        invocation_graph_json(&graph),
        render_invocation_graph(&graph),
    ))
}

/// JSON and text views of a saved two-runtime comparison.
pub(crate) fn runtime_views(file: &Path) -> Result<(String, String), CliError> {
    let value = read_json(file)?;
    check_schema(&value, RUNTIME_COMPARISON_SCHEMA, file)?;
    let side = |name: &str| -> Result<(RuntimeIdentity, String), CliError> {
        let s = value
            .get(name)
            .ok_or_else(|| usage(format!("{}: `{name}` is missing", file.display())))?;
        let runtime: RuntimeIdentity = serde_json::from_value(s["runtime"].clone())
            .map_err(|e| usage(format!("{}: `{name}.runtime`: {e}", file.display())))?;
        let outcome = s["outcome"]
            .as_str()
            .ok_or_else(|| usage(format!("{}: `{name}.outcome` is not text", file.display())))?
            .to_owned();
        Ok((runtime, outcome))
    };
    let case = value["case"]
        .as_str()
        .ok_or_else(|| usage(format!("{}: `case` is not text", file.display())))?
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
