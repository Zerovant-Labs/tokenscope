//! Read-only HTTP views of saved assessment and capability documents.
//!
//! `POST /api/assess/<name>` and `POST /api/capabilities/<name>` take the saved document in the request body and answer
//! with the same versioned JSON (or text, with `?format=text`) that the `tokenscope assess` and `tokenscope capabilities`
//! commands print. Nothing is read from the server's file system, nothing is executed, fetched or stored, and every
//! request is bounded by the server's body limit. The monitor-freshness and delivery-state views read local state files
//! and stay command-line only.

use crate::capabilities;
use serde_json::Value;
use tokenscope_model::campaign_analysis::{CampaignCoverage, DifferentialComparison};
use tokenscope_scan::product;

/// A view of one document: its JSON and its text.
pub(crate) struct View {
    pub json: String,
    pub text: String,
}

/// A refusal: HTTP status and message. 404 for an unknown view, 400 for a document that is refused.
pub(crate) type Refusal = (u16, String);

const ASSESS: &[&str] = &[
    "pilot",
    "history",
    "compare",
    "verify",
    "compat",
    "retests",
    "freshness",
    "delivery",
    "subscriptions",
    "status",
];
const CAPABILITIES: &[&str] = &[
    "graph",
    "chain",
    "session",
    "workers",
    "runtimes",
    "coverage",
    "differential",
];

/// Whether `path` names one of the read-only view routes.
pub(crate) fn is_view_path(path: &str) -> bool {
    split(path).is_some()
}

fn split(path: &str) -> Option<(&str, &str)> {
    let (family, name) = path.strip_prefix("/api/")?.split_once('/')?;
    let known = match family {
        "assess" => ASSESS,
        "capabilities" => CAPABILITIES,
        _ => return None,
    };
    known.contains(&name).then_some((family, name))
}

fn bad(why: impl std::fmt::Display) -> Refusal {
    (400, why.to_string())
}

fn object(body: &[u8]) -> Result<serde_json::Map<String, Value>, Refusal> {
    match serde_json::from_slice(body).map_err(|e| bad(format!("invalid JSON: {e}")))? {
        Value::Object(map) => Ok(map),
        _ => Err(bad("the body must be a JSON object")),
    }
}

/// A named member of the body, re-serialized for the facade, which takes bytes.
fn member(map: &serde_json::Map<String, Value>, name: &str) -> Result<Vec<u8>, Refusal> {
    let value = map
        .get(name)
        .ok_or_else(|| bad(format!("`{name}` is missing")))?;
    serde_json::to_vec(value).map_err(bad)
}

fn product_view(
    result: Result<product::ProductOutput, product::ProductError>,
) -> Result<View, Refusal> {
    let out = result.map_err(bad)?;
    Ok(View {
        json: String::from_utf8_lossy(&out.json).into_owned(),
        text: out.text,
    })
}

fn pair(result: Result<(String, String), crate::commands::CliError>) -> Result<View, Refusal> {
    let (json, text) = result.map_err(bad)?;
    Ok(View { json, text })
}

/// Produce the view for `path`, or refuse. `query` is the raw query string (`step` for a graph).
pub(crate) fn view(path: &str, query: &str, body: &[u8], now: u64) -> Result<View, Refusal> {
    let (family, name) = split(path).ok_or((404, "unknown endpoint".to_owned()))?;
    let label = "request body";
    match (family, name) {
        ("assess", "pilot") => {
            let m = object(body)?;
            product_view(product::pilot_report(
                &member(&m, "scope")?,
                &member(&m, "scan")?,
            ))
        }
        ("assess", "history") => {
            let m = object(body)?;
            let slot = m.get("assessed_slot").and_then(Value::as_u64);
            product_view(product::lifecycle_history(&member(&m, "history")?, slot))
        }
        ("assess", "compare") => {
            let m = object(body)?;
            product_view(product::lifecycle_compare(
                &member(&m, "earlier")?,
                &member(&m, "later")?,
            ))
        }
        ("assess", "verify") => {
            let m = object(body)?;
            let at = m.get("at").and_then(Value::as_u64).unwrap_or(now);
            product_view(product::verify_signed(
                &member(&m, "document")?,
                &member(&m, "signers")?,
                at,
            ))
        }
        ("assess", "compat") => {
            let m = object(body)?;
            product_view(product::compat_report(&member(&m, "scope")?))
        }
        ("assess", "freshness") => {
            let m = object(body)?;
            let slot = m.get("latest_finalized_slot").and_then(Value::as_u64);
            product_view(product::monitor_freshness_bytes(
                &member(&m, "state")?,
                slot,
            ))
        }
        ("assess", "delivery") => product_view(product::delivery_state_bytes(body)),
        ("assess", "subscriptions") => product_view(product::subscriptions_bytes(body)),
        ("assess", "status") => {
            let m = object(body)?;
            let ledger = m.get("ledger").map(|_| member(&m, "ledger")).transpose()?;
            product_view(product::delivery_status_bytes(
                &member(&m, "state")?,
                ledger.as_deref(),
            ))
        }
        ("assess", "retests") => product_view(product::retest_ledger(body)),
        ("capabilities", "graph") => {
            let value: Value =
                serde_json::from_slice(body).map_err(|e| bad(format!("invalid JSON: {e}")))?;
            let step = query
                .split('&')
                .find_map(|p| p.strip_prefix("step="))
                .map_or(Ok(1), str::parse::<usize>)
                .map_err(|_| bad("`step` is not a number"))?;
            pair(capabilities::graph_views_of(value, label, step))
        }
        ("capabilities", "chain") => {
            let value: Value =
                serde_json::from_slice(body).map_err(|e| bad(format!("invalid JSON: {e}")))?;
            pair(capabilities::chain_views_of(&value, label))
        }
        ("capabilities", "session") => {
            let value: Value =
                serde_json::from_slice(body).map_err(|e| bad(format!("invalid JSON: {e}")))?;
            pair(capabilities::session_views_of(&value, label))
        }
        ("capabilities", "workers") => {
            let text = std::str::from_utf8(body).map_err(|_| bad("the body is not UTF-8"))?;
            pair(capabilities::workers_views_of(text, label))
        }
        ("capabilities", "runtimes") => {
            let value: Value =
                serde_json::from_slice(body).map_err(|e| bad(format!("invalid JSON: {e}")))?;
            pair(capabilities::runtime_views_of(&value, label))
        }
        ("capabilities", "coverage") => {
            let text = std::str::from_utf8(body).map_err(|_| bad("the body is not UTF-8"))?;
            let campaign = capabilities::campaign_of(text, label).map_err(bad)?;
            let report = CampaignCoverage::from_campaign(&campaign);
            Ok(View {
                json: report.to_json(),
                text: report.render(),
            })
        }
        ("capabilities", "differential") => {
            let m = object(body)?;
            let load = |name: &str| -> Result<_, Refusal> {
                let text = String::from_utf8(member(&m, name)?).map_err(bad)?;
                capabilities::campaign_of(&text, name).map_err(bad)
            };
            let report = DifferentialComparison::compare(&load("left")?, &load("right")?);
            Ok(View {
                json: report.to_json(),
                text: report.render(),
            })
        }
        _ => Err((404, "unknown endpoint".to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/assess/");

    fn doc(name: &str) -> Value {
        let bytes = std::fs::read(format!("{DIR}{name}")).unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn fw(name: &str) -> Value {
        let bytes = std::fs::read(format!("{DIR}campaign-analysis/{name}")).unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn body(pairs: &[(&str, Value)]) -> Vec<u8> {
        let map: serde_json::Map<String, Value> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect();
        serde_json::to_vec(&Value::Object(map)).unwrap()
    }

    #[test]
    fn every_view_answers_with_its_schema_and_text() {
        let cases: Vec<(&str, &str, Vec<u8>, &str)> = vec![
            (
                "/api/assess/pilot",
                "",
                body(&[
                    ("scope", doc("pilot-scope.json")),
                    ("scan", doc("pilot-scan.json")),
                ]),
                "tokenscope-scan",
            ),
            (
                "/api/assess/history",
                "",
                body(&[("history", doc("history.json"))]),
                "tokenscope-scan",
            ),
            (
                "/api/assess/compare",
                "",
                body(&[
                    ("earlier", doc("pilot-report-earlier.json")),
                    ("later", doc("pilot-report-later.json")),
                ]),
                "tokenscope-scan",
            ),
            (
                "/api/assess/compat",
                "",
                body(&[("scope", doc("compat-scope.json"))]),
                "tokenscope-scan",
            ),
            (
                "/api/assess/retests",
                "",
                serde_json::to_vec(&doc("retest-ledger.json")).unwrap(),
                "tokenscope-scan",
            ),
            (
                "/api/assess/subscriptions",
                "",
                serde_json::to_vec(&doc("monitor/state-four-subscriptions.json")).unwrap(),
                "tokenscope-scan.subscriptions",
            ),
            (
                "/api/assess/status",
                "",
                body(&[("state", doc("monitor/state-four-subscriptions.json"))]),
                "tokenscope-scan.delivery-status",
            ),
            (
                "/api/assess/freshness",
                "",
                body(&[("state", doc("monitor-state.json"))]),
                "tokenscope-scan.monitor-freshness",
            ),
            (
                "/api/assess/delivery",
                "",
                serde_json::to_vec(&doc("delivery-state.json")).unwrap(),
                "tokenscope-scan.delivery-state",
            ),
            (
                "/api/capabilities/graph",
                "",
                serde_json::to_vec(&doc("invocation-graph.json")).unwrap(),
                "tokenscope.invocation-graph",
            ),
            (
                "/api/capabilities/chain",
                "",
                serde_json::to_vec(&doc("stateful-chain.json")).unwrap(),
                "tokenscope.stateful-chain",
            ),
            (
                "/api/capabilities/session",
                "",
                serde_json::to_vec(&fw("session-chain.json")).unwrap(),
                "tokenscope.session-chain",
            ),
            (
                "/api/capabilities/workers",
                "",
                serde_json::to_vec(&fw("worker-run.json")).unwrap(),
                "tokenscope.worker-run",
            ),
            (
                "/api/capabilities/runtimes",
                "",
                serde_json::to_vec(&doc("runtime-comparison.json")).unwrap(),
                "tokenscope.runtime-comparison",
            ),
        ];
        for (path, query, body, schema) in cases {
            let v = view(path, query, &body, 0).unwrap_or_else(|e| panic!("{path}: {e:?}"));
            assert!(
                v.json.contains(schema),
                "{path}: {}",
                &v.json[..v.json.len().min(200)]
            );
            assert!(!v.text.trim().is_empty(), "{path} has no text view");
        }
    }

    #[test]
    fn verification_uses_the_stated_time_and_refuses_what_is_not_authentic() {
        let ok = body(&[
            ("document", doc("signed-pilot-report.json")),
            ("signers", doc("signers.json")),
            ("at", Value::from(1_u64)),
        ]);
        let v = view("/api/assess/verify", "", &ok, 0).unwrap();
        assert!(v.json.contains("authentication"), "{}", v.json);
        let mut tampered = doc("signed-pilot-report.json");
        tampered["report"]["summary"] = Value::from("edited after signing");
        let edited = body(&[("document", tampered), ("signers", doc("signers.json"))]);
        if let Ok(v) = view("/api/assess/verify", "", &edited, 1) {
            assert!(
                !v.json.contains("\"state\":\"authenticated\""),
                "{}",
                v.json
            );
        }
    }

    #[test]
    fn bad_input_is_a_refusal_not_a_panic() {
        for (path, input) in [
            ("/api/assess/pilot", &b"not json"[..]),
            ("/api/assess/pilot", b"[]"),
            ("/api/assess/pilot", b"{}"),
            (
                "/api/capabilities/chain",
                b"{\"schema\":\"other\",\"schema_version\":1}",
            ),
            ("/api/capabilities/differential", b"{\"left\":1}"),
            ("/api/capabilities/coverage", b"{}"),
        ] {
            let e = view(path, "", input, 0)
                .err()
                .unwrap_or_else(|| panic!("{path} accepted bad input"));
            assert_eq!(e.0, 400, "{path}");
        }
        assert_eq!(view("/api/assess/nope", "", b"{}", 0).err().unwrap().0, 404);
        assert_eq!(
            view("/api/capabilities/graph", "step=x", b"{}", 0)
                .err()
                .unwrap()
                .0,
            400
        );
    }

    #[test]
    fn a_missing_graph_step_is_refused() {
        let run = serde_json::to_vec(&doc("sbf-run-share-ledger.json")).unwrap();
        assert!(view("/api/capabilities/graph", "step=1", &run, 0).is_ok());
        let e = view("/api/capabilities/graph", "step=999", &run, 0)
            .err()
            .unwrap();
        assert_eq!(e.0, 400);
        assert!(e.1.contains("does not exist"), "{}", e.1);
    }

    #[test]
    fn route_names_are_exact() {
        assert!(is_view_path("/api/assess/pilot"));
        assert!(!is_view_path("/api/assess/"));
        assert!(is_view_path("/api/assess/freshness"));
        assert!(!is_view_path("/api/assess/poll"));
        assert!(!is_view_path("/api/assess/send"));
        assert!(!is_view_path("/api/capabilities/../scan"));
        assert!(!is_view_path("/api/scan"));
    }
}
