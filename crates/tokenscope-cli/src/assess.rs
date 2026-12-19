//! `tokenscope assess`: the pilot, lifecycle, authenticity, compatibility and monitoring results of the Scan component, over
//! saved synthetic files. Each command calls `tokenscope_scan::product` and prints what it returns; no rule lives here.
//! Nothing runs a scan, opens a connection or reaches a network.

use std::{
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use clap::{Subcommand, ValueEnum};
use tokenscope_scan::product::{self, ProductError, ProductOutput};

use crate::{EXIT_OK, EXIT_VIOLATIONS, commands::CliError};

/// Largest input file read.
const MAX_INPUT: u64 = 8 * 1024 * 1024;

/// Output of an `assess` command.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum AssessFormat {
    /// Human-readable text.
    Text,
    /// The versioned JSON document.
    Json,
}

/// `assess` subcommands. All inputs are saved synthetic files; unknown and unassessed results stay as they are.
#[derive(Debug, Subcommand)]
pub enum AssessCommand {
    /// Pilot assessment of a saved synthetic scan against a scope.
    Pilot {
        /// Pilot scope JSON.
        #[arg(long)]
        scope: PathBuf,
        /// Saved scan report JSON (its summary must start with SYNTHETIC).
        #[arg(long)]
        scan: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: AssessFormat,
    },
    /// Upgrade, authority and configuration history of a program.
    History {
        /// Upgrade history JSON.
        history: PathBuf,
        /// Slot the assessment was made at, to say whether it is current or stale.
        #[arg(long)]
        assessed_slot: Option<u64>,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: AssessFormat,
    },
    /// Compare two saved pilot reports (earlier, then later).
    Compare {
        /// Earlier pilot report JSON.
        earlier: PathBuf,
        /// Later pilot report JSON.
        later: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: AssessFormat,
    },
    /// Check the signature of a signed report against a signers file. Exit 1 unless it is authenticated.
    Verify {
        /// Signed (or unsigned) report document.
        document: PathBuf,
        /// Signers file naming the keys that may sign.
        #[arg(long)]
        signers: PathBuf,
        /// Unix time to judge key periods at (default: now).
        #[arg(long)]
        at: Option<u64>,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: AssessFormat,
    },
    /// Wallet, custody, issuer-policy and extension compatibility of a synthetic scope.
    Compat {
        /// Compatibility scope JSON.
        scope: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: AssessFormat,
    },
    /// How fresh a monitor's observations are, and what about them is authenticated.
    Freshness {
        /// Monitor state file.
        state: PathBuf,
        /// Latest finalized slot, to report how far behind the last observation is.
        #[arg(long)]
        latest_slot: Option<u64>,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: AssessFormat,
    },
    /// Delivery state of a monitor sender: what was acknowledged, what is pending, and where each fact came from.
    Delivery {
        /// Sender ledger file (written by the Scan monitor sender).
        ledger: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: AssessFormat,
    },
    /// Human-approved retest requests recorded from monitoring. Nothing is ever run.
    Retests {
        /// Retest ledger JSON.
        ledger: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: AssessFormat,
    },
}

fn read(path: &Path) -> Result<Vec<u8>, CliError> {
    let fail = |why: String| CliError::Usage(format!("{}: {why}", path.display()));
    let size = std::fs::metadata(path)
        .map_err(|e| fail(e.to_string()))?
        .len();
    if size > MAX_INPUT {
        return Err(fail(format!("larger than {MAX_INPUT} bytes")));
    }
    std::fs::read(path).map_err(|e| fail(e.to_string()))
}

fn read_value(path: &Path) -> Result<serde_json::Value, CliError> {
    serde_json::from_slice(&read(path)?)
        .map_err(|e| CliError::Usage(format!("{}: {e}", path.display())))
}

fn print(
    result: Result<ProductOutput, ProductError>,
    format: AssessFormat,
    out: &mut dyn Write,
) -> Result<ProductOutput, CliError> {
    let output = result.map_err(|e| CliError::Usage(e.to_string()))?;
    match format {
        AssessFormat::Json => out.write_all(&output.json)?,
        AssessFormat::Text => writeln!(out, "{}", output.text.trim_end())?,
    }
    Ok(output)
}

pub(crate) fn run(command: AssessCommand, out: &mut dyn Write) -> Result<i32, CliError> {
    match command {
        AssessCommand::Pilot {
            scope,
            scan,
            format,
        } => {
            print(
                product::pilot_report(&read(&scope)?, &read(&scan)?),
                format,
                out,
            )?;
        }
        AssessCommand::History {
            history,
            assessed_slot,
            format,
        } => {
            print(
                product::lifecycle_history(&read(&history)?, assessed_slot),
                format,
                out,
            )?;
        }
        AssessCommand::Compare {
            earlier,
            later,
            format,
        } => {
            print(
                product::lifecycle_compare(&read(&earlier)?, &read(&later)?),
                format,
                out,
            )?;
        }
        AssessCommand::Verify {
            document,
            signers,
            at,
            format,
        } => {
            let now = match at {
                Some(t) => t,
                None => SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|e| CliError::Setup(e.to_string()))?
                    .as_secs(),
            };
            let output = print(
                product::verify_signed(&read(&document)?, &read(&signers)?, now),
                format,
                out,
            )?;
            let value: serde_json::Value =
                serde_json::from_slice(&output.json).map_err(|e| CliError::Setup(e.to_string()))?;
            if value["authentication"]["state"] != "authenticated" {
                return Ok(EXIT_VIOLATIONS);
            }
        }
        AssessCommand::Compat { scope, format } => {
            print(product::compat_report(&read(&scope)?), format, out)?;
        }
        AssessCommand::Freshness {
            state,
            latest_slot,
            format,
        } => {
            print(product::monitor_freshness(&state, latest_slot), format, out)?;
        }
        AssessCommand::Delivery { ledger, format } => {
            read(&ledger)?;
            print(product::delivery_state(&ledger), format, out)?;
        }
        AssessCommand::Retests { ledger, format } => {
            print(product::retest_ledger(&read(&ledger)?), format, out)?;
        }
    }
    Ok(EXIT_OK)
}

/// One page per result that the files in `dir` allow, by the standard example names. Each page is exactly the text the
/// matching `assess` command prints. A page that cannot be produced says why instead of being left out, so a bad file
/// is visible. At least one standard file must be present.
pub(crate) fn pages_from_dir(dir: &Path) -> Result<Vec<(String, String)>, CliError> {
    let file = |name: &str| {
        let p = dir.join(name);
        p.is_file().then_some(p)
    };
    let page = |name: &str, r: Result<ProductOutput, CliError>| {
        let text = match r {
            Ok(o) => o.text.trim_end().to_owned(),
            Err(e) => format!("Could not be shown: {e}"),
        };
        (name.to_owned(), text)
    };
    let facade =
        |r: Result<ProductOutput, ProductError>| r.map_err(|e| CliError::Usage(e.to_string()));
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| CliError::Setup(e.to_string()))?
        .as_secs();
    let mut pages = Vec::new();
    if let (Some(scope), Some(scan)) = (file("pilot-scope.json"), file("pilot-scan.json")) {
        pages.push(page(
            "Pilot",
            read(&scope).and_then(|s| facade(product::pilot_report(&s, &read(&scan)?))),
        ));
    }
    if let Some(h) = file("history.json") {
        pages.push(page(
            "History",
            read(&h).and_then(|b| facade(product::lifecycle_history(&b, None))),
        ));
    }
    if let (Some(a), Some(b)) = (
        file("pilot-report-earlier.json"),
        file("pilot-report-later.json"),
    ) {
        pages.push(page(
            "Compare",
            read(&a).and_then(|x| facade(product::lifecycle_compare(&x, &read(&b)?))),
        ));
    }
    if let (Some(d), Some(s)) = (file("signed-pilot-report.json"), file("signers.json")) {
        pages.push(page(
            "Authenticity",
            read(&d).and_then(|x| facade(product::verify_signed(&x, &read(&s)?, now))),
        ));
    }
    if let Some(c) = file("compat-scope.json") {
        pages.push(page(
            "Compatibility",
            read(&c).and_then(|b| facade(product::compat_report(&b))),
        ));
    }
    if let Some(m) = file("monitor-state.json") {
        pages.push(page(
            "Freshness",
            facade(product::monitor_freshness(&m, None)),
        ));
    }
    if let Some(l) = file("delivery-state.json") {
        pages.push(page("Delivery", facade(product::delivery_state(&l))));
    }
    if let Some(m) = file("monitor-state.json") {
        pages.push(page("Subscriptions", facade(product::subscriptions(&m))));
        let ledger = file("delivery-state.json");
        pages.push(page(
            "Delivery status",
            facade(product::delivery_status(&m, ledger.as_deref())),
        ));
    }
    let text_page = |name: &str, r: Result<(String, String), CliError>| {
        let text = match r {
            Ok((_, text)) => text.trim_end().to_owned(),
            Err(e) => format!("Could not be shown: {e}"),
        };
        (name.to_owned(), text)
    };
    if let Some(g) = file("invocation-graph.json") {
        pages.push(text_page("Graph", crate::capabilities::graph_views(&g, 1)));
    }
    if let Some(r) = file("runtime-comparison.json") {
        pages.push(text_page(
            "Runtimes",
            crate::capabilities::runtime_views(&r),
        ));
    }
    if let Some(c) = file("stateful-chain.json") {
        pages.push(text_page("Chain", crate::capabilities::chain_views(&c)));
    }
    if let Some(c) = file("session-chain.json") {
        pages.push(text_page(
            "Session",
            read_value(&c)
                .and_then(|v| crate::capabilities::session_views_of(&v, "session-chain.json")),
        ));
    }
    if let Some(w) = file("worker-run.json") {
        pages.push(text_page(
            "Workers",
            read(&w).and_then(|b| {
                crate::capabilities::workers_views_of(
                    &String::from_utf8_lossy(&b),
                    "worker-run.json",
                )
            }),
        ));
    }
    if let Some(c) = file("campaign.json") {
        pages.push(text_page(
            "Coverage",
            crate::capabilities::coverage_views(&c),
        ));
        if let Some(other) = file("campaign-other.json") {
            pages.push(text_page(
                "Differential",
                crate::capabilities::differential_views(&c, &other),
            ));
        }
    }
    if let Some(r) = file("retest-ledger.json") {
        pages.push(page(
            "Retests",
            read(&r).and_then(|b| facade(product::retest_ledger(&b))),
        ));
    }
    if pages.is_empty() {
        return Err(CliError::Usage(format!(
            "{}: none of the standard assessment files are here (see docs/guides/assess.md)",
            dir.display()
        )));
    }
    Ok(pages)
}
