//! Protected readiness and metrics for the provider. Counters live in memory and reset on restart.
//! Nothing here reports a version, host, path, endpoint or secret.

use std::{
    collections::BTreeMap,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

/// What the provider has done since it started.
pub(crate) struct Stats {
    started: Instant,
    pub(crate) active: AtomicU64,
    pub(crate) shed: AtomicU64,
    pub(crate) deadline_stops: AtomicU64,
    pub(crate) cancellations: AtomicU64,
    statuses: Mutex<BTreeMap<u16, u64>>,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            started: Instant::now(),
            active: AtomicU64::new(0),
            shed: AtomicU64::new(0),
            deadline_stops: AtomicU64::new(0),
            cancellations: AtomicU64::new(0),
            statuses: Mutex::default(),
        }
    }
}

impl Stats {
    pub(crate) fn answered(&self, status: u16) {
        let mut statuses = self.statuses.lock().unwrap_or_else(PoisonError::into_inner);
        *statuses.entry(status).or_default() += 1;
    }

    /// Whether this process can take a workload: a free slot and a worker it can start. RPC
    /// reachability is left to an external probe, so readiness causes no outbound request.
    pub(crate) fn readiness(&self, limit: u64, worker: bool) -> (bool, String) {
        let capacity = self.active.load(Ordering::SeqCst) <= limit.saturating_sub(1);
        let ready = capacity && worker;
        let body = serde_json::json!({
            "ready": ready,
            "checks": {"capacity": capacity, "worker": worker},
        });
        (ready, body.to_string())
    }

    pub(crate) fn metrics(&self, limit: u64) -> String {
        let statuses = self.statuses.lock().unwrap_or_else(PoisonError::into_inner);
        serde_json::json!({
            "uptime_seconds": self.started.elapsed().as_secs(),
            "active_workers": self.active.load(Ordering::SeqCst),
            "worker_limit": limit,
            "responses_by_status": *statuses,
            "shed_total": self.shed.load(Ordering::SeqCst),
            "deadline_stops_total": self.deadline_stops.load(Ordering::SeqCst),
            "cancellations_total": self.cancellations.load(Ordering::SeqCst),
        })
        .to_string()
    }
}
