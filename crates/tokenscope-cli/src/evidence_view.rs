//! Read-only views of saved evidence through the Framework VIEW-1 projection.
//!
//! Loading parses and projects the saved bytes. It never starts a scenario, worker, RPC call or
//! replay and writes no file. The Framework owns what each state means. This module only chooses
//! how to print it, and never turns an unresolved field into zero, false or a pass.

use std::{fmt::Write as _, path::Path};

use serde::Serialize;
use tokenscope_model::IdentityBinding;
use tokenscope_model::evidence_view::{
    Evidence, EvidenceKind, EvidenceView, ExecutionView, ImportedEvidence, Quantity, StepView,
};

use crate::ViewKind;

impl From<ViewKind> for EvidenceKind {
    fn from(kind: ViewKind) -> Self {
        match kind {
            ViewKind::Campaign => Self::Campaign,
            ViewKind::Trace => Self::Trace,
            ViewKind::Report => Self::Report,
            ViewKind::RedactedReport => Self::RedactedReport,
            ViewKind::Batch => Self::Batch,
        }
    }
}

/// Read one saved artifact and project it. Applies the 32 MiB document limit before parsing and
/// validates the declared kind and `schema_version`. The error text names the file.
pub(crate) fn load(path: &Path, kind: ViewKind) -> Result<ImportedEvidence, String> {
    let text = tokenscope_core::read_document(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    tokenscope_report::import_evidence(kind.into(), &text)
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// Serialized name of a plain enum, such as an outcome or a severity.
fn name<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(text)) => text,
        Ok(other) => other.to_string(),
        Err(_) => "unavailable".into(),
    }
}

/// An exact quantity: its base-10 digits, then the unit and scale when the source names them.
pub(crate) fn quantity(value: &Quantity) -> String {
    let mut text = value.decimal().to_string();
    if let Some(unit) = value.unit() {
        let _ = write!(text, " {unit}");
    }
    if let Some(scale) = value.scale().filter(|scale| *scale > 0) {
        let _ = write!(text, " (scale {scale})");
    }
    text
}

/// A field with its availability. Everything but an observed value prints as its state.
pub(crate) fn shown<T>(evidence: &Evidence<T>, show: impl FnOnce(&T) -> String) -> String {
    match evidence {
        Evidence::Observed { value } => show(value),
        Evidence::Absent => "absent".into(),
        Evidence::Missing => "missing".into(),
        Evidence::Unknown => "unknown".into(),
        Evidence::Redacted => "redacted".into(),
        Evidence::Unavailable => "unavailable".into(),
    }
}

fn text_of(evidence: &Evidence<String>) -> String {
    shown(evidence, Clone::clone)
}

fn quantity_of(evidence: &Evidence<Quantity>) -> String {
    shown(evidence, quantity)
}

fn flag_of(evidence: &Evidence<bool>) -> String {
    shown(evidence, |value| value.to_string())
}

/// Human-readable form of a projection, one fact per line.
pub(crate) fn render_text(view: &EvidenceView) -> String {
    let mut text = String::new();
    let source = &view.source;
    let _ = writeln!(text, "source     {}", name(&source.kind));
    let _ = writeln!(
        text,
        "schema     {}",
        shown(&source.schema_version, |v| v.to_string())
    );
    let _ = writeln!(text, "id         {}", text_of(&source.id));
    if !matches!(source.campaign_id, Evidence::Absent) {
        let _ = writeln!(text, "campaign   {}", text_of(&source.campaign_id));
    }
    let _ = writeln!(text, "sha256     {}", source.sha256);
    for (label, digest) in [
        ("campaign digest", &source.source_campaign_sha256),
        ("batch spec", &source.batch_spec_sha256),
    ] {
        if !matches!(digest, Evidence::Absent) {
            let _ = writeln!(text, "{label:<10} {}", text_of(digest));
        }
    }
    let _ = writeln!(text, "target     {}", text_of(&view.target));
    let _ = writeln!(text, "seed       {}", quantity_of(&view.seed));
    let totals = shown(&view.totals, |totals| {
        totals
            .iter()
            .map(|(label, count)| format!("{label} {}", quantity(count)))
            .collect::<Vec<_>>()
            .join("  ")
    });
    let _ = writeln!(text, "totals     {totals}");

    match &view.runs {
        Evidence::Observed { value: runs } => {
            let _ = writeln!(text, "runs       {}", runs.len());
            for run in runs {
                let _ = writeln!(
                    text,
                    "  run {} {}  outcome {}  verdicts {}  compute units {}  {}",
                    run.position,
                    run.status.label(),
                    name(&run.outcome),
                    flag_of(&run.has_applicable_verdicts),
                    quantity_of(&run.compute_units),
                    text_of(&run.name),
                );
                if let Evidence::Observed { value } = &run.setup_error {
                    let _ = writeln!(text, "    setup error: {value}");
                }
                if let Evidence::Observed { value } = &run.execution {
                    render_execution(&mut text, value, "    ");
                } else {
                    let _ = writeln!(
                        text,
                        "    execution {}",
                        shown(&run.execution, |_| String::new())
                    );
                }
            }
        }
        other => {
            let _ = writeln!(text, "runs       {}", shown(other, |_| String::new()));
        }
    }
    if let Evidence::Observed { value } = &view.execution {
        render_execution(&mut text, value, "  ");
    }

    match &view.findings {
        Evidence::Observed { value: findings } => {
            let _ = writeln!(text, "findings   {}", findings.len());
            for finding in findings {
                let _ = writeln!(
                    text,
                    "  {} {} {} {}",
                    text_of(&finding.id),
                    name(&finding.class),
                    name(&finding.severity),
                    text_of(&finding.invariant_id),
                );
            }
        }
        other => {
            let _ = writeln!(text, "findings   {}", shown(other, |_| String::new()));
        }
    }
    if let Evidence::Observed { value: checks } = &view.batch_checks {
        let _ = writeln!(text, "batch checks {}", checks.len());
        for check in checks {
            let _ = writeln!(
                text,
                "  step {} {} {}  {}",
                check.step_index,
                check.rule_id,
                name(&check.status),
                check.message
            );
        }
    }
    text
}

fn render_execution(text: &mut String, execution: &ExecutionView, indent: &str) {
    let _ = writeln!(
        text,
        "{indent}model {}  target {}",
        shown(&execution.model, name),
        text_of(&execution.target)
    );
    for step in &execution.steps {
        render_step(text, step, indent);
    }
    match &execution.required_properties {
        Evidence::Observed { value } => {
            let _ = writeln!(
                text,
                "{indent}required properties {} {}  complete {}  satisfied {}  applicable positions {}",
                value.profile_id,
                value.profile_version,
                value.complete,
                flag_of(&value.satisfied),
                quantity(&value.applicable_positions),
            );
            let digest = value.declaration_sha256.as_deref();
            let _ = writeln!(
                text,
                "{indent}declaration binding {}",
                declaration_binding(value.identity, digest)
            );
            let _ = writeln!(text, "{indent}declaration sha256 {}", shown_digest(digest));
        }
        other => {
            let _ = writeln!(
                text,
                "{indent}required properties {}",
                shown(other, |_| String::new())
            );
            // A ledger exists but cannot be read, for example a stale observation digest.
            if matches!(
                other,
                Evidence::Unavailable | Evidence::Redacted | Evidence::Missing
            ) {
                let _ = writeln!(
                    text,
                    "{indent}declaration binding {}",
                    shown(other, |_| String::new())
                );
            }
        }
    }
    if let Evidence::Observed { value: positions } = &execution.required_positions {
        for position in positions {
            let _ = writeln!(
                text,
                "{indent}  property {} at step {} {}",
                position.property_index,
                position.step_index,
                name(&position.status)
            );
        }
    }
}

/// How a recorded ledger stands against the declaration it names, in Framework's terms. This
/// labels what was recorded. It is not an acceptance result.
fn declaration_binding(identity: Option<IdentityBinding>, digest: Option<&str>) -> &'static str {
    match (identity, digest) {
        (Some(IdentityBinding::Bound), Some(value)) if well_formed(value) => {
            "bound (as recorded, not an acceptance)"
        }
        (Some(IdentityBinding::Mismatched), _) => "mismatched",
        (None, None) => "historical: no declaration digest recorded",
        _ => "unestablished",
    }
}

/// The recorded digest is file text. Only a well-formed SHA-256 is printed.
fn shown_digest(digest: Option<&str>) -> &str {
    match digest {
        None => "not recorded",
        Some(value) if well_formed(value) => value,
        Some(_) => "malformed",
    }
}

fn well_formed(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn render_step(text: &mut String, step: &StepView, indent: &str) {
    let _ = writeln!(
        text,
        "{indent}step {} {}  {}  compute units {}",
        step.position,
        step.status.label(),
        text_of(&step.action),
        quantity_of(&step.compute_units),
    );
    if let Evidence::Observed { value } = &step.error {
        let _ = writeln!(text, "{indent}  error: {value}");
    }
    if let Evidence::Observed { value } = &step.observation {
        for flow in &value.value_flows {
            let _ = writeln!(
                text,
                "{indent}  flow {} {} {}: {} -> {} (delta {})",
                flow.account,
                flow.asset,
                flow.kind,
                quantity(&flow.before),
                quantity(&flow.after),
                quantity(&flow.delta),
            );
        }
    } else {
        let _ = writeln!(
            text,
            "{indent}  observation {}",
            shown(&step.observation, |_| String::new())
        );
    }
}
