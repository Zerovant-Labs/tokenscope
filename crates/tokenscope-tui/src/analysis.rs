//! The Analysis screen's content: progress, observed coverage, worker status and resource limits, chains and sessions,
//! differential results and economic findings.
//!
//! Everything is read from the finished campaign held by the app and from saved files in the output directory
//! (`worker-run-*.json`, an `analysis/` folder of saved chain, session and economic documents, and the other stored
//! campaigns for the differential). Nothing is executed, and a section with nothing to show says why.

use std::path::{Path, PathBuf};

use serde_json::Value;
use tokenscope_core::isolated::WorkerRun;
use tokenscope_model::{
    Campaign,
    campaign_analysis::{CampaignCoverage, DifferentialComparison, SessionChain, StatefulChain},
};

use crate::app::App;

fn files(dir: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefix) && n.ends_with(".json"))
        })
        .collect();
    found.sort();
    found
}

fn read(path: &Path) -> Result<String, String> {
    tokenscope_core::read_document(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

fn heading(out: &mut Vec<String>, title: &str) {
    if !out.is_empty() {
        out.push(String::new());
    }
    out.push(title.to_owned());
}

fn indented(out: &mut Vec<String>, text: &str) {
    out.extend(text.trim_end().lines().map(|l| format!("  {l}")));
}

/// The previous stored campaign (not `current`) in `dir`, newest first, for the differential.
fn previous(dir: &Path, current: &str) -> Option<(String, Campaign)> {
    let mut dirs: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with("cp_") && n != current && e.path().join("campaign.json").is_file()
        })
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    dirs.sort();
    let (_, path) = dirs.pop()?;
    let text = read(&path.join("campaign.json")).ok()?;
    Some((name(&path), Campaign::from_json(&text).ok()?))
}

/// The lines of the screen, in order.
pub fn lines(app: &App) -> Vec<String> {
    let mut out = Vec::new();
    let dir = &app.opts.out_dir;

    if let Some(w) = &app.workers {
        heading(&mut out, "Live workers");
        out.push(format!(
            "  {} worker(s): {} active, {} queued, {} completed ({} read from the journal), {} failed{}",
            w.workers,
            w.active.len(),
            w.queued,
            w.completed,
            w.resumed,
            w.failed.len(),
            if w.cancelling { "; cancellation requested" } else { "" }
        ));
        for name in &w.active {
            out.push(format!("    running: {name}"));
        }
        for (name, why) in &w.failed {
            out.push(format!("    failed: {name}: {why}"));
        }
        if let Some(reason) = &w.refused {
            out.push(format!("    refused before any worker started: {reason}"));
        }
        if w.limits.is_empty() {
            out.push("    resource limits: none requested".into());
        }
        for (limit, status) in &w.limits {
            out.push(format!("    resource limit {limit}: {status}"));
        }
        out.push(
            "    per-process resource usage and coverage progress are not collected in worker mode"
                .into(),
        );
    } else if app.opts.workers.is_some() {
        heading(&mut out, "Live workers");
        out.push("  Waiting for the first worker report.".into());
    }

    heading(&mut out, "Live findings");
    let findings: usize = app
        .runs
        .iter()
        .map(|r| {
            usize::from(matches!(
                r.outcome,
                tokenscope_model::OutcomeClass::InvariantViolation
            ))
        })
        .sum();
    out.push(format!(
        "  {findings} of {} scenarios finished so far violated an invariant{}",
        app.runs.len(),
        if app.running {
            " (the campaign is still running)"
        } else {
            ""
        }
    ));

    heading(&mut out, "Campaign progress");
    out.push(format!(
        "  {} of {} scenarios finished{}{}{}  ({:.1}s)",
        app.runs.len(),
        app.total,
        if app.running { ", running" } else { "" },
        if app.cancelled {
            ", cancelled: the runs held are incomplete"
        } else {
            ""
        },
        if app.incomplete {
            ", incomplete: worker failures, no campaign"
        } else {
            ""
        },
        app.elapsed.as_secs_f64()
    ));

    heading(&mut out, "Observed coverage");
    match &app.campaign {
        Some(campaign) => indented(
            &mut out,
            &CampaignCoverage::from_campaign(campaign).render(),
        ),
        None => out.push("  Available when the campaign has finished.".into()),
    }

    heading(&mut out, "Worker execution and resource limits");
    let records = files(dir, "worker-run-");
    if records.is_empty() {
        out.push(format!(
            "  No worker record in {}. A record is written when `run --workers` ends with scenarios that did not complete.",
            dir.display()
        ));
    }
    for path in records {
        out.push(format!("  {}", name(&path)));
        match read(&path)
            .and_then(|t| WorkerRun::parse(&t).map_err(|e| format!("{}: {e}", name(&path))))
        {
            Ok(run) => {
                indented(&mut out, &run.render());
                let doc: Value = serde_json::from_str(&run.to_json()).unwrap_or(Value::Null);
                match doc["limits"]["enforcement"].as_object() {
                    Some(map) if !map.is_empty() => {
                        out.push("    resource limits:".into());
                        for (limit, status) in map {
                            out.push(format!(
                                "      {limit}: {}",
                                status.as_str().unwrap_or("unreported")
                            ));
                        }
                    }
                    _ => out.push("    resource limits: none requested".into()),
                }
            }
            Err(e) => out.push(format!("    could not be shown: {e}")),
        }
    }

    heading(&mut out, "Chains and sessions");
    let analysis = dir.join("analysis");
    let mut any = false;
    for path in files(&analysis, "stateful-chain") {
        any = true;
        out.push(format!("  {}", name(&path)));
        match read(&path).and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()))
        {
            Ok(v) => match (
                serde_json::from_value(v["links"].clone()),
                serde_json::from_value(v["stopped"].clone()),
            ) {
                (Ok(links), Ok(stopped)) => {
                    let chain = StatefulChain::new(links, stopped);
                    if v["chain_id"] != chain.id.as_str() {
                        out.push("    refused: its id does not match its content".into());
                    } else {
                        indented(&mut out, &chain.render());
                    }
                }
                _ => out.push("    not a stateful chain".into()),
            },
            Err(e) => out.push(format!("    could not be shown: {e}")),
        }
    }
    for path in files(&analysis, "session-chain") {
        any = true;
        out.push(format!("  {}", name(&path)));
        match read(&path).and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()))
        {
            Ok(v) => match (
                serde_json::from_value(v["links"].clone()),
                serde_json::from_value(v["stopped"].clone()),
            ) {
                (Ok(links), Ok(stopped)) => {
                    let chain = SessionChain::new(links, stopped);
                    if v["chain_id"] != chain.id.as_str() {
                        out.push("    refused: its id does not match its content".into());
                    } else {
                        indented(&mut out, &chain.render());
                    }
                }
                _ => out.push("    not a session chain".into()),
            },
            Err(e) => out.push(format!("    could not be shown: {e}")),
        }
    }
    if !any {
        out.push(format!(
            "  None saved. Put `tokenscope chain --out` and session-chain documents in {}.",
            analysis.display()
        ));
    }

    heading(&mut out, "Differential results");
    match &app.campaign {
        Some(campaign) => match previous(dir, &campaign.id) {
            Some((other, before)) => {
                out.push(format!(
                    "  this campaign against the previous stored one ({other})"
                ));
                indented(
                    &mut out,
                    &DifferentialComparison::compare(&before, campaign).render(),
                );
            }
            None => out.push("  Needs a second stored campaign in the output directory.".into()),
        },
        None => out.push("  Available when the campaign has finished.".into()),
    }

    heading(&mut out, "Economic findings");
    let economic = files(&analysis, "economic");
    if economic.is_empty() {
        out.push("  None saved (`tokenscope capabilities economic --format json` output in analysis/economic*.json).".into());
    }
    for path in economic {
        out.push(format!("  {}", name(&path)));
        match read(&path).and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()))
        {
            Ok(v) if v["schema"] == "tokenscope.economic-checks" => {
                out.push(format!(
                    "    overall: {}",
                    v["overall"].as_str().unwrap_or("unavailable")
                ));
                for check in v["checks"].as_array().into_iter().flatten() {
                    out.push(format!(
                        "    {}: {}",
                        check["name"]
                            .as_str()
                            .or(check["id"].as_str())
                            .unwrap_or("check"),
                        check["verdict"]
                            .as_str()
                            .or(check["status"].as_str())
                            .unwrap_or("unavailable")
                    ));
                }
            }
            Ok(_) => out.push("    not an economic-checks document".into()),
            Err(e) => out.push(format!("    could not be shown: {e}")),
        }
    }
    out
}
