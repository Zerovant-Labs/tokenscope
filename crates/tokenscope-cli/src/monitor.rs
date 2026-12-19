//! `tokenscope monitor`: Scan's local monitoring operations and synthetic report signing.
//!
//! Nothing here reaches a network unless it is told where: `send` posts to the receiver URL given (plain http only to
//! loopback; a remote receiver needs https and `--allow-non-loopback`), and `subscribe` and `poll` read accounts from the `--rpc-url` given.
//! Keys are synthetic development keys only: signing refuses a seed file or key id that is not marked synthetic.
//! Secrets and seeds are read from files and never printed.

use std::{
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use clap::{Subcommand, ValueEnum};
use tokenscope_scan::{
    id::Cluster,
    product::{self, ProductError, ProductOutput, SendRequest},
    rpc::HttpRpc,
};

use crate::commands::CliError;

const MAX_INPUT: u64 = 8 * 1024 * 1024;

/// Output format.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum MonitorFormat {
    /// Human-readable text.
    Text,
    /// The versioned JSON document.
    Json,
}

/// `monitor` subcommands.
#[derive(Debug, Subcommand)]
pub enum MonitorCommand {
    /// Deliver the saved events to a receiver, resuming from the consumer's cursor. Loopback by default.
    Send {
        /// Saved monitor state holding the events.
        #[arg(long)]
        state: PathBuf,
        /// Delivery state file for this consumer and receiver (created on first use).
        #[arg(long)]
        delivery_state: PathBuf,
        /// Consumer name whose cursor tracks what was delivered.
        #[arg(long)]
        consumer: String,
        /// Receiver, `http://HOST:PORT/PATH`.
        #[arg(long)]
        url: String,
        /// File holding the shared secret (at least 32 bytes). Never printed.
        #[arg(long)]
        secret_file: PathBuf,
        /// Allow a receiver that is not loopback. A remote receiver must be `https` (certificate and host name are
        /// always validated); plaintext `http` is refused for any host that is not loopback, even with this flag.
        #[arg(long, alias = "allow-remote")]
        allow_non_loopback: bool,
        /// An extra certificate authority (PEM) to trust for an `https` receiver, such as a private CA. The
        /// platform's usual roots are trusted as well. Validation cannot be turned off.
        #[arg(long, value_name = "FILE")]
        ca_file: Option<PathBuf>,
        /// Tries per event for transient failures.
        #[arg(long, default_value_t = 3)]
        attempts: u32,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: MonitorFormat,
    },
    /// Subscribe to a program from a saved synthetic scan report, reading its accounts from the RPC endpoint given.
    Subscribe {
        /// Saved monitor state (created if absent).
        #[arg(long)]
        state: PathBuf,
        /// Saved scan report JSON.
        #[arg(long)]
        report: PathBuf,
        /// A configuration account to follow. Repeatable.
        #[arg(long = "account", value_name = "ADDRESS")]
        accounts: Vec<String>,
        /// Cluster the report is for: mainnet, devnet or testnet.
        #[arg(long)]
        cluster: String,
        /// RPC endpoint to read from. Required: nothing is fetched from a default.
        #[arg(long)]
        rpc_url: String,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: MonitorFormat,
    },
    /// Remove a subscription.
    Unsubscribe {
        /// Saved monitor state.
        #[arg(long)]
        state: PathBuf,
        /// Subscription id.
        subscription: String,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: MonitorFormat,
    },
    /// Poll one subscription once from the RPC endpoint given, recording any change as an event.
    Poll {
        /// Saved monitor state.
        #[arg(long)]
        state: PathBuf,
        /// Subscription id.
        subscription: String,
        /// Cluster of the subscription: mainnet, devnet or testnet.
        #[arg(long)]
        cluster: String,
        /// RPC endpoint to read from. Required.
        #[arg(long)]
        rpc_url: String,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: MonitorFormat,
    },
    /// List the subscriptions.
    Subscriptions {
        /// Saved monitor state.
        #[arg(long)]
        state: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: MonitorFormat,
    },
    /// Remove events every consumer has acknowledged.
    Prune {
        /// Saved monitor state.
        #[arg(long)]
        state: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: MonitorFormat,
    },
    /// Delivery status: freshness, consumer cursors and, with `--ledger`, the delivery ledger.
    Status {
        /// Saved monitor state.
        #[arg(long)]
        state: PathBuf,
        /// A delivery ledger to include.
        #[arg(long)]
        ledger: Option<PathBuf>,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: MonitorFormat,
    },
    /// Sign a saved report with a synthetic development key. Refuses any other key.
    Sign {
        /// Saved report JSON.
        report: PathBuf,
        /// Key id, which must start with `synthetic-`.
        #[arg(long)]
        key_id: String,
        /// Seed file, which must start with `SYNTHETIC`.
        #[arg(long)]
        seed_file: PathBuf,
        /// Unix seconds recorded as the signing time (default: now).
        #[arg(long)]
        signed_at: Option<u64>,
        /// Output format.
        #[arg(long, value_enum, default_value = "json")]
        format: MonitorFormat,
    },
    /// Create a synthetic development key: an owner-only seed file (never overwritten, never printed) and the entry
    /// for a signers file.
    Keygen {
        /// Seed file to create.
        #[arg(long)]
        seed_file: PathBuf,
        /// Key id, which must start with `synthetic-`.
        #[arg(long)]
        key_id: String,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: MonitorFormat,
    },
}

fn usage(why: impl Into<String>) -> CliError {
    CliError::Usage(why.into())
}

fn read(path: &Path) -> Result<Vec<u8>, CliError> {
    let fail = |why: String| usage(format!("{}: {why}", path.display()));
    if std::fs::metadata(path)
        .map_err(|e| fail(e.to_string()))?
        .len()
        > MAX_INPUT
    {
        return Err(fail(format!("larger than {MAX_INPUT} bytes")));
    }
    std::fs::read(path).map_err(|e| fail(e.to_string()))
}

fn cluster(name: &str) -> Result<Cluster, CliError> {
    Cluster::from_hint(name).ok_or_else(|| {
        usage(format!(
            "unknown cluster `{name}`; expected mainnet, devnet or testnet"
        ))
    })
}

fn print(
    result: Result<ProductOutput, ProductError>,
    format: MonitorFormat,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let output = result.map_err(|e| usage(e.to_string()))?;
    match format {
        MonitorFormat::Json => out.write_all(&output.json)?,
        MonitorFormat::Text => writeln!(out, "{}", output.text.trim_end())?,
    }
    Ok(())
}

fn now() -> Result<u64, CliError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .map_err(|e| CliError::Setup(e.to_string()))
}

pub(crate) fn run(command: MonitorCommand, out: &mut dyn Write) -> Result<i32, CliError> {
    match command {
        MonitorCommand::Send {
            state,
            delivery_state,
            consumer,
            url,
            secret_file,
            allow_non_loopback,
            ca_file,
            attempts,
            format,
        } => {
            let mut request =
                SendRequest::new(&state, &delivery_state, &consumer, &url, &secret_file);
            request.allow_non_loopback = allow_non_loopback;
            request.ca_file = ca_file.as_deref();
            request.max_attempts = attempts;
            print(product::send(&request), format, out)?;
        }
        MonitorCommand::Subscribe {
            state,
            report,
            accounts,
            cluster: name,
            rpc_url,
            format,
        } => {
            let rpc = HttpRpc::with_endpoint(cluster(&name)?, rpc_url);
            print(
                product::subscribe(&state, &read(&report)?, &accounts, &rpc),
                format,
                out,
            )?;
        }
        MonitorCommand::Unsubscribe {
            state,
            subscription,
            format,
        } => print(product::unsubscribe(&state, &subscription), format, out)?,
        MonitorCommand::Poll {
            state,
            subscription,
            cluster: name,
            rpc_url,
            format,
        } => {
            let rpc = HttpRpc::with_endpoint(cluster(&name)?, rpc_url);
            print(product::poll(&state, &subscription, &rpc), format, out)?;
        }
        MonitorCommand::Subscriptions { state, format } => {
            print(product::subscriptions(&state), format, out)?;
        }
        MonitorCommand::Prune { state, format } => print(product::prune(&state), format, out)?,
        MonitorCommand::Status {
            state,
            ledger,
            format,
        } => print(
            product::delivery_status(&state, ledger.as_deref()),
            format,
            out,
        )?,
        MonitorCommand::Sign {
            report,
            key_id,
            seed_file,
            signed_at,
            format,
        } => {
            let at = match signed_at {
                Some(t) => t,
                None => now()?,
            };
            print(
                product::sign_report(&read(&report)?, &key_id, &seed_file, at),
                format,
                out,
            )?;
        }
        MonitorCommand::Keygen {
            seed_file,
            key_id,
            format,
        } => print(product::generate_dev_key(&seed_file, &key_id), format, out)?,
    }
    Ok(crate::EXIT_OK)
}
