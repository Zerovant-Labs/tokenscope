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
            // Shown by `analysis`, never through the VIEW-1 projection.
            ViewKind::Analysis => {
                unreachable!("an analysis document is not a VIEW-1 evidence kind")
            }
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

/// Make one line of file-derived text safe to print. Control characters, including line breaks,
/// and invisible direction controls are written as visible escapes, as the terminal UI does. A
/// value can then neither drive the terminal nor start a line of its own.
pub(crate) fn safe(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\t' => out.push_str("    "),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\x{:02x}", u32::from(c))),
            '\u{061c}'
            | '\u{200b}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
            | '\u{feff}' => out.push_str(&format!("\\u{{{:04x}}}", u32::from(ch))),
            c => out.push(c),
        }
    }
    out
}

/// A safe identifier that shares its line with values this renderer states. The renderer
/// separates columns with two spaces, so a run of spaces, or a space that is not the ASCII one,
/// is escaped too and the value cannot pose as a further column.
pub(crate) fn field(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut after_space = false;
    for ch in safe(text).chars() {
        if ch == ' ' && after_space {
            out.push_str("\\x20");
            continue;
        }
        after_space = ch == ' ';
        if ch != ' ' && ch.is_whitespace() {
            out.push_str(&format!("\\u{{{:04x}}}", u32::from(ch)));
        } else {
            out.push(ch);
        }
    }
    out
}

/// Append one sanitized line. Every line of the text view goes through here.
macro_rules! view_line {
    ($text:expr, $($format:tt)*) => {{
        $text.push_str(&safe(&format!($($format)*)));
        $text.push('\n');
    }};
}

/// Human-readable form of a projection, one fact per line.
pub(crate) fn render_text(view: &EvidenceView) -> String {
    let mut text = String::new();
    let source = &view.source;
    view_line!(text, "source     {}", name(&source.kind));
    view_line!(
        text,
        "schema     {}",
        shown(&source.schema_version, |v| v.to_string())
    );
    view_line!(text, "id         {}", field(&text_of(&source.id)));
    if !matches!(source.campaign_id, Evidence::Absent) {
        view_line!(text, "campaign   {}", field(&text_of(&source.campaign_id)));
    }
    view_line!(text, "sha256     {}", source.sha256);
    for (label, digest) in [
        ("campaign digest", &source.source_campaign_sha256),
        ("batch spec", &source.batch_spec_sha256),
    ] {
        if !matches!(digest, Evidence::Absent) {
            view_line!(text, "{label:<10} {}", text_of(digest));
        }
    }
    view_line!(text, "target     {}", field(&text_of(&view.target)));
    view_line!(text, "seed       {}", quantity_of(&view.seed));
    let totals = shown(&view.totals, |totals| {
        totals
            .iter()
            .map(|(label, count)| format!("{label} {}", quantity(count)))
            .collect::<Vec<_>>()
            .join("  ")
    });
    view_line!(text, "totals     {totals}");

    match &view.runs {
        Evidence::Observed { value: runs } => {
            view_line!(text, "runs       {}", runs.len());
            for run in runs {
                view_line!(
                    text,
                    "  run {} {}  outcome {}  verdicts {}  compute units {}  {}",
                    run.position,
                    run.status.label(),
                    name(&run.outcome),
                    flag_of(&run.has_applicable_verdicts),
                    quantity_of(&run.compute_units),
                    field(&text_of(&run.name)),
                );
                if let Evidence::Observed { value } = &run.setup_error {
                    view_line!(text, "    setup error: {value}");
                }
                if let Evidence::Observed { value } = &run.execution {
                    render_execution(&mut text, value, "    ");
                } else {
                    view_line!(
                        text,
                        "    execution {}",
                        shown(&run.execution, |_| String::new())
                    );
                }
            }
        }
        other => {
            view_line!(text, "runs       {}", shown(other, |_| String::new()));
        }
    }
    if let Evidence::Observed { value } = &view.execution {
        render_execution(&mut text, value, "  ");
    }

    match &view.findings {
        Evidence::Observed { value: findings } => {
            view_line!(text, "findings   {}", findings.len());
            for finding in findings {
                view_line!(
                    text,
                    "  {} {} {} {}",
                    field(&text_of(&finding.id)),
                    name(&finding.class),
                    name(&finding.severity),
                    field(&text_of(&finding.invariant_id)),
                );
            }
        }
        other => {
            view_line!(text, "findings   {}", shown(other, |_| String::new()));
        }
    }
    if let Evidence::Observed { value: checks } = &view.batch_checks {
        view_line!(text, "batch checks {}", checks.len());
        for check in checks {
            view_line!(
                text,
                "  step {} {} {}  {}",
                check.step_index,
                field(&check.rule_id),
                name(&check.status),
                check.message
            );
        }
    }
    text
}

fn render_execution(text: &mut String, execution: &ExecutionView, indent: &str) {
    view_line!(
        text,
        "{indent}model {}  target {}",
        shown(&execution.model, name),
        field(&text_of(&execution.target))
    );
    for step in &execution.steps {
        render_step(text, step, indent);
    }
    match &execution.required_properties {
        Evidence::Observed { value } => {
            view_line!(
                text,
                "{indent}required properties {} {}  complete {}  satisfied {}  applicable positions {}",
                field(&value.profile_id),
                field(&value.profile_version),
                value.complete,
                flag_of(&value.satisfied),
                quantity(&value.applicable_positions),
            );
            let digest = value.declaration_sha256.as_deref();
            view_line!(
                text,
                "{indent}declaration binding {}",
                declaration_binding(value.identity, digest)
            );
            view_line!(text, "{indent}declaration sha256 {}", shown_digest(digest));
        }
        other => {
            view_line!(
                text,
                "{indent}required properties {}",
                shown(other, |_| String::new())
            );
            // A ledger exists but cannot be read, for example a stale observation digest.
            if matches!(
                other,
                Evidence::Unavailable | Evidence::Redacted | Evidence::Missing
            ) {
                view_line!(
                    text,
                    "{indent}declaration binding {}",
                    shown(other, |_| String::new())
                );
            }
        }
    }
    if let Evidence::Observed { value: positions } = &execution.required_positions {
        for position in positions {
            view_line!(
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
    view_line!(
        text,
        "{indent}step {} {}  {}  compute units {}",
        step.position,
        step.status.label(),
        field(&text_of(&step.action)),
        quantity_of(&step.compute_units),
    );
    if let Evidence::Observed { value } = &step.error {
        view_line!(text, "{indent}  error: {value}");
    }
    if let Evidence::Observed { value } = &step.observation {
        for flow in &value.value_flows {
            view_line!(
                text,
                "{indent}  flow {} {} {}: {} -> {} (delta {})",
                field(&flow.account),
                field(&flow.asset),
                field(&flow.kind),
                quantity(&flow.before),
                quantity(&flow.after),
                quantity(&flow.delta),
            );
        }
    } else {
        view_line!(
            text,
            "{indent}  observation {}",
            shown(&step.observation, |_| String::new())
        );
    }
}

#[cfg(test)]
mod safe_text_tests {
    use super::{field, safe};

    #[test]
    fn control_and_direction_characters_become_visible() {
        for (raw, shown) in [
            ("a\nb", "a\\nb"),
            ("a\rb", "a\\rb"),
            ("a\tb", "a    b"),
            ("\u{1b}[2J", "\\x1b[2J"),
            ("\u{7}\u{8}\u{7f}\u{9b}", "\\x07\\x08\\x7f\\x9b"),
            (
                "\u{202e}\u{2066}\u{200b}\u{2028}\u{feff}",
                "\\u{202e}\\u{2066}\\u{200b}\\u{2028}\\u{feff}",
            ),
        ] {
            assert_eq!(safe(raw), shown);
            assert_eq!(safe(shown), shown, "escaping is stable");
        }
    }

    #[test]
    fn ordinary_unicode_and_spacing_are_kept() {
        for text in [
            "café 第二 naïve",
            "👩\u{200d}💻 e\u{301}",
            "two  spaces and <tags>",
        ] {
            assert_eq!(safe(text), text);
        }
        assert_eq!(field("noisy-min swap 2"), "noisy-min swap 2");
    }

    #[test]
    fn an_identifier_cannot_pose_as_further_columns() {
        assert_eq!(field("p 1  complete true"), "p 1 \\x20complete true");
        assert_eq!(field("a\u{a0}\u{3000}b"), "a\\u{00a0}\\u{3000}b");
    }
}
