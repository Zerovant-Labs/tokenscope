//! Read-only analysis of saved documents, for `view --kind analysis` and `report --analysis`.
//!
//! A document names its schema; the matching Framework or Scan reader renders it. Nothing is executed, fetched or
//! re-run, and a document that does not match its own schema, id or counts is refused rather than shown.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tokenscope_model::Campaign;
use tokenscope_model::campaign_analysis::{CampaignCoverage, DifferentialComparison};

use crate::capabilities as cap;
use crate::commands::CliError;

/// Schemas that are rendered output of an analysis: they have no reader, so they are shown as recorded.
const RECORDED: [&str; 3] = [
    "tokenscope.campaign-coverage",
    "tokenscope.differential-comparison",
    "tokenscope.economic-checks",
];

fn usage(why: impl Into<String>) -> CliError {
    CliError::Usage(why.into())
}

/// JSON and text for one saved document, chosen by its `schema`. A saved campaign (no `schema`) shows its observed
/// coverage.
pub(crate) fn document(text: &str, label: &str) -> Result<(String, String), CliError> {
    let value: Value =
        serde_json::from_str(text).map_err(|e| usage(format!("{label}: not JSON: {e}")))?;
    let schema = value.get("schema").and_then(Value::as_str);
    match schema {
        Some("tokenscope.invocation-graph") => cap::graph_views_of(value, label, 1),
        Some("tokenscope.stateful-chain") => cap::chain_views_of(&value, label),
        Some("tokenscope.session-chain") => cap::session_views_of(&value, label),
        Some("tokenscope.runtime-comparison") => cap::runtime_views_of(&value, label),
        Some("tokenscope.worker-run") => cap::workers_views_of(text, label),
        Some(s) if RECORDED.contains(&s) => {
            let pretty = serde_json::to_string_pretty(&value).map_err(|e| usage(e.to_string()))?;
            Ok((
                value.to_string(),
                format!("{s} (shown as recorded; it is an analysis output)\n{pretty}\n"),
            ))
        }
        Some(other) => Err(usage(format!(
            "{label}: schema `{other}` is not one this view knows (invocation-graph, stateful-chain, session-chain, runtime-comparison, worker-run, campaign-coverage, differential-comparison, economic-checks)"
        ))),
        // The plain input structures the capability commands also accept, which carry no schema of their own.
        None if value.get("case").is_some() && value.get("left").is_some() => {
            cap::runtime_views_of(&value, label)
        }
        None if value.get("steps").is_some() || value.get("nodes").is_some() => {
            cap::graph_views_of(value, label, 1)
        }
        None => {
            let campaign = cap::campaign_of(text, label)?;
            let report = CampaignCoverage::from_campaign(&campaign);
            Ok((report.to_json(), report.render()))
        }
    }
}

/// The analysis appended to a report: coverage of the campaign, worker records found next to it, an optional
/// differential against another stored campaign, attached documents and an upgrade history.
pub(crate) struct Analysis {
    pub json: Value,
    pub text: String,
}

pub(crate) struct Inputs<'a> {
    pub campaign: &'a Campaign,
    pub against: Option<&'a Campaign>,
    pub out_dir: &'a Path,
    pub attach: &'a [PathBuf],
    pub history: Option<&'a Path>,
}

fn read(path: &Path) -> Result<String, CliError> {
    tokenscope_core::read_document(path).map_err(|e| usage(format!("{}: {e}", path.display())))
}

/// The worker-run records `run --workers` wrote beside the campaigns, in name order.
fn worker_records(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("worker-run-") && n.ends_with(".json"))
        })
        .collect();
    found.sort();
    found
}

pub(crate) fn build(inputs: &Inputs<'_>) -> Result<Analysis, CliError> {
    let mut text = String::from("\nAnalysis (read-only; nothing was run again)\n\n");
    let mut json = serde_json::Map::new();
    let section = |text: &mut String, title: &str, body: &str| {
        text.push_str(&format!("== {title} ==\n{}\n\n", body.trim_end()));
    };

    let coverage = CampaignCoverage::from_campaign(inputs.campaign);
    section(&mut text, "Observed coverage", &coverage.render());
    json.insert("coverage".into(), parse(&coverage.to_json())?);

    if let Some(other) = inputs.against {
        let diff = DifferentialComparison::compare(inputs.campaign, other);
        section(&mut text, "Differential comparison", &diff.render());
        json.insert("differential".into(), parse(&diff.to_json())?);
    }

    let mut workers = Vec::new();
    for path in worker_records(inputs.out_dir) {
        let label = path.display().to_string();
        let (j, t) = cap::workers_views_of(&read(&path)?, &label)?;
        section(
            &mut text,
            &format!("Worker record {}", file_name(&path)),
            &t,
        );
        workers.push(parse(&j)?);
    }
    if workers.is_empty() {
        section(
            &mut text,
            "Worker records",
            "none found next to this campaign (a run without --workers, or every scenario completed)",
        );
    }
    json.insert("worker_runs".into(), Value::Array(workers));

    let mut attached = Vec::new();
    for path in inputs.attach {
        let label = path.display().to_string();
        let (j, t) = document(&read(path)?, &label)?;
        section(&mut text, &format!("Attached {}", file_name(path)), &t);
        attached.push(json!({ "file": file_name(path), "view": parse(&j)? }));
    }
    json.insert("attached".into(), Value::Array(attached));

    if let Some(path) = inputs.history {
        let out = tokenscope_scan::product::lifecycle_history(read(path)?.as_bytes(), None)
            .map_err(|e| usage(format!("{}: {e}", path.display())))?;
        section(&mut text, "Program upgrade history", &out.text);
        json.insert(
            "upgrade_history".into(),
            parse(&String::from_utf8_lossy(&out.json))?,
        );
    }
    Ok(Analysis {
        json: Value::Object(json),
        text,
    })
}

fn parse(text: &str) -> Result<Value, CliError> {
    serde_json::from_str(text).map_err(|e| CliError::Setup(e.to_string()))
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}
