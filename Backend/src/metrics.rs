//! Post-download timing and active transfer speed accounting.
//! Uses reference-counted intervals so overlapping parallel streams are never
//! double-counted, excludes queue/schedule wait, separates pauses and local
//! processing from active network transfer, and excludes reused/imported bytes.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
#[cfg(test)]
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub started_at: u64,
    pub finished_at: u64,
    pub total_ms: u64,
    pub transfer_ms: u64,
    pub processing_ms: u64,
    pub paused_ms: u64,
    pub transferred_bytes: u64,
    pub avg_speed_bps: Option<u64>,
    pub reused_bytes: u64,
    pub imported_only: bool,
    pub outcome: String,
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

struct ClockState {
    started_at: u64,
    prior_total_ms: u64,
    prior_transfer_ms: u64,
    prior_processing_ms: u64,
    prior_paused_ms: u64,
    prior_transferred_bytes: u64,
    prior_reused_bytes: u64,
    imported_mode: bool,

    active_transfers: usize,
    transfer_since: Option<Instant>,
    run_transfer_ms: u64,

    active_processing: usize,
    processing_since: Option<Instant>,
    run_processing_ms: u64,

    active_pauses: usize,
    pause_since: Option<Instant>,
    run_paused_ms: u64,

    run_transferred_bytes: u64,
    run_reused_bytes: u64,
}

impl ClockState {
    fn end_transfer(&mut self, now: Instant) {
        if self.active_transfers == 0 {
            return;
        }
        self.active_transfers -= 1;
        if self.active_transfers == 0 {
            if let Some(since) = self.transfer_since.take() {
                self.run_transfer_ms = self
                    .run_transfer_ms
                    .saturating_add(now.saturating_duration_since(since).as_millis() as u64);
            }
        }
    }

    fn end_processing(&mut self, now: Instant) {
        if self.active_processing == 0 {
            return;
        }
        self.active_processing -= 1;
        if self.active_processing == 0 {
            if let Some(since) = self.processing_since.take() {
                self.run_processing_ms = self
                    .run_processing_ms
                    .saturating_add(now.saturating_duration_since(since).as_millis() as u64);
            }
        }
    }

    fn end_pause(&mut self, now: Instant) {
        if self.active_pauses == 0 {
            return;
        }
        self.active_pauses -= 1;
        if self.active_pauses == 0 {
            if let Some(since) = self.pause_since.take() {
                self.run_paused_ms = self
                    .run_paused_ms
                    .saturating_add(now.saturating_duration_since(since).as_millis() as u64);
            }
        }
    }
}

pub struct JobTracker {
    state: Mutex<ClockState>,
    run_start: Instant,
}

impl JobTracker {
    pub fn start(previous_summary: Option<&Value>, imported_mode: bool) -> Arc<Self> {
        let prev: Option<Summary> = previous_summary
            .and_then(|v| serde_json::from_value(v.clone()).ok());
        let started_at = prev
            .as_ref()
            .filter(|s| s.started_at > 0)
            .map(|s| s.started_at)
            .unwrap_or_else(now_unix_secs);
        let state = ClockState {
            started_at,
            prior_total_ms: prev.as_ref().map_or(0, |s| s.total_ms),
            prior_transfer_ms: prev.as_ref().map_or(0, |s| s.transfer_ms),
            prior_processing_ms: prev.as_ref().map_or(0, |s| s.processing_ms),
            prior_paused_ms: prev.as_ref().map_or(0, |s| s.paused_ms),
            prior_transferred_bytes: prev.as_ref().map_or(0, |s| s.transferred_bytes),
            prior_reused_bytes: prev.as_ref().map_or(0, |s| s.reused_bytes),
            imported_mode: imported_mode || prev.as_ref().is_some_and(|s| s.imported_only && s.transferred_bytes == 0),
            active_transfers: 0,
            transfer_since: None,
            run_transfer_ms: 0,
            active_processing: 0,
            processing_since: None,
            run_processing_ms: 0,
            active_pauses: 0,
            pause_since: None,
            run_paused_ms: 0,
            run_transferred_bytes: 0,
            run_reused_bytes: 0,
        };
        Arc::new(Self {
            state: Mutex::new(state),
            run_start: Instant::now(),
        })
    }

    pub fn begin_transfer(self: &Arc<Self>) -> TransferGuard {
        let mut s = self.state.lock().unwrap();
        if s.active_transfers == 0 {
            s.transfer_since = Some(Instant::now());
        }
        s.active_transfers += 1;
        TransferGuard(self.clone())
    }

    pub fn begin_processing(self: &Arc<Self>) -> ProcessingGuard {
        let mut s = self.state.lock().unwrap();
        if s.active_processing == 0 {
            s.processing_since = Some(Instant::now());
        }
        s.active_processing += 1;
        ProcessingGuard(self.clone())
    }

    pub fn begin_pause(self: &Arc<Self>) -> PauseGuard {
        let mut s = self.state.lock().unwrap();
        if s.active_pauses == 0 {
            s.pause_since = Some(Instant::now());
        }
        s.active_pauses += 1;
        PauseGuard(self.clone())
    }

    pub fn add_transferred_bytes(&self, n: u64) {
        if n == 0 {
            return;
        }
        let mut s = self.state.lock().unwrap();
        s.run_transferred_bytes = s.run_transferred_bytes.saturating_add(n);
    }

    pub fn add_reused_bytes(&self, n: u64) {
        if n == 0 {
            return;
        }
        let mut s = self.state.lock().unwrap();
        s.run_reused_bytes = s.run_reused_bytes.saturating_add(n);
    }

    pub fn finalize(&self, outcome: &str) -> Summary {
        let now = Instant::now();
        let s = self.state.lock().unwrap();
        let open_transfer = s
            .transfer_since
            .map_or(0, |t| now.saturating_duration_since(t).as_millis() as u64);
        let open_processing = s
            .processing_since
            .map_or(0, |t| now.saturating_duration_since(t).as_millis() as u64);
        let open_paused = s
            .pause_since
            .map_or(0, |t| now.saturating_duration_since(t).as_millis() as u64);

        let transfer_ms = s
            .prior_transfer_ms
            .saturating_add(s.run_transfer_ms)
            .saturating_add(open_transfer);
        let processing_ms = s
            .prior_processing_ms
            .saturating_add(s.run_processing_ms)
            .saturating_add(open_processing);
        let paused_ms = s
            .prior_paused_ms
            .saturating_add(s.run_paused_ms)
            .saturating_add(open_paused);
        let run_elapsed_ms = now.saturating_duration_since(self.run_start).as_millis() as u64;
        let parts_sum = s
            .run_transfer_ms
            .saturating_add(open_transfer)
            .saturating_add(s.run_processing_ms)
            .saturating_add(open_processing)
            .saturating_add(s.run_paused_ms)
            .saturating_add(open_paused);
        let total_ms = s
            .prior_total_ms
            .saturating_add(run_elapsed_ms.max(parts_sum));

        let transferred_bytes = s
            .prior_transferred_bytes
            .saturating_add(s.run_transferred_bytes);
        let reused_bytes = s.prior_reused_bytes.saturating_add(s.run_reused_bytes);
        let imported_only = s.imported_mode && transferred_bytes == 0
            || (transferred_bytes == 0 && reused_bytes > 0);
        let avg_speed_bps = if transferred_bytes > 0 && transfer_ms > 0 {
            Some(((transferred_bytes as f64) / (transfer_ms as f64 / 1000.0)).round() as u64)
        } else {
            None
        };

        Summary {
            started_at: s.started_at,
            finished_at: now_unix_secs(),
            total_ms,
            transfer_ms,
            processing_ms,
            paused_ms,
            transferred_bytes,
            avg_speed_bps,
            reused_bytes,
            imported_only,
            outcome: outcome.to_owned(),
        }
    }

    #[cfg(test)]
    fn record_interval_for_test(&self, transfer: Duration, pause: Duration, processing: Duration) {
        let mut s = self.state.lock().unwrap();
        s.run_transfer_ms = s.run_transfer_ms.saturating_add(transfer.as_millis() as u64);
        s.run_paused_ms = s.run_paused_ms.saturating_add(pause.as_millis() as u64);
        s.run_processing_ms = s
            .run_processing_ms
            .saturating_add(processing.as_millis() as u64);
    }
}

pub struct TransferGuard(Arc<JobTracker>);
impl Drop for TransferGuard {
    fn drop(&mut self) {
        self.0.state.lock().unwrap().end_transfer(Instant::now());
    }
}

pub struct ProcessingGuard(Arc<JobTracker>);
impl Drop for ProcessingGuard {
    fn drop(&mut self) {
        self.0.state.lock().unwrap().end_processing(Instant::now());
    }
}

pub struct PauseGuard(Arc<JobTracker>);
impl Drop for PauseGuard {
    fn drop(&mut self) {
        self.0.state.lock().unwrap().end_pause(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn exact_10s_transfer_5s_pause_3s_processing_gives_2mib_s_and_18s_total() {
        let tracker = JobTracker::start(None, false);
        tracker.add_transferred_bytes(20 * 1024 * 1024);
        tracker.record_interval_for_test(
            Duration::from_secs(10),
            Duration::from_secs(5),
            Duration::from_secs(3),
        );
        let summary = tracker.finalize("done");
        assert_eq!(summary.transfer_ms, 10_000);
        assert_eq!(summary.paused_ms, 5_000);
        assert_eq!(summary.processing_ms, 3_000);
        assert_eq!(summary.total_ms, 18_000);
        assert_eq!(summary.transferred_bytes, 20 * 1024 * 1024);
        assert_eq!(summary.avg_speed_bps, Some(2 * 1024 * 1024));
        assert_eq!(crate::format::rate(summary.avg_speed_bps.unwrap()), "2.00 MiB/s");
        assert!(!summary.imported_only);
        assert_eq!(summary.outcome, "done");
    }

    #[test]
    fn parallel_overlapping_transfers_do_not_double_count_duration() {
        let tracker = JobTracker::start(None, false);
        let g1 = tracker.begin_transfer();
        std::thread::sleep(Duration::from_millis(60));
        let g2 = tracker.begin_transfer();
        std::thread::sleep(Duration::from_millis(60));
        tracker.add_transferred_bytes(10 * 1024 * 1024);
        drop(g1);
        std::thread::sleep(Duration::from_millis(60));
        tracker.add_transferred_bytes(10 * 1024 * 1024);
        drop(g2);
        let summary = tracker.finalize("done");
        // Total wall time is ~180 ms, NOT ~240 ms (double-counted).
        assert!(
            summary.transfer_ms >= 150 && summary.transfer_ms < 280,
            "unexpected transfer_ms: {}",
            summary.transfer_ms
        );
        assert_eq!(summary.transferred_bytes, 20 * 1024 * 1024);
    }

    #[test]
    fn stop_resume_accumulates_without_double_counting_or_losing_start() {
        let first = JobTracker::start(None, false);
        first.add_transferred_bytes(10 * 1024 * 1024);
        first.record_interval_for_test(
            Duration::from_secs(5),
            Duration::from_secs(2),
            Duration::from_secs(1),
        );
        let paused = first.finalize("cancelled");
        let saved = json!(paused);

        let resumed = JobTracker::start(Some(&saved), false);
        resumed.add_transferred_bytes(10 * 1024 * 1024);
        resumed.record_interval_for_test(
            Duration::from_secs(5),
            Duration::from_secs(0),
            Duration::from_secs(2),
        );
        let done = resumed.finalize("done");
        assert_eq!(done.started_at, paused.started_at);
        assert_eq!(done.transferred_bytes, 20 * 1024 * 1024);
        assert_eq!(done.transfer_ms, 10_000);
        assert_eq!(done.paused_ms, 2_000);
        assert_eq!(done.processing_ms, 3_000);
        assert_eq!(done.total_ms, 15_000);
        assert_eq!(done.avg_speed_bps, Some(2 * 1024 * 1024));
        assert_eq!(done.outcome, "done");
    }

    #[test]
    fn imported_and_reused_only_records_have_no_network_speed() {
        let tracker = JobTracker::start(None, true);
        tracker.add_reused_bytes(15 * 1024 * 1024);
        let summary = tracker.finalize("done");
        assert!(summary.imported_only);
        assert_eq!(summary.transferred_bytes, 0);
        assert_eq!(summary.reused_bytes, 15 * 1024 * 1024);
        assert_eq!(summary.avg_speed_bps, None);
    }

    #[test]
    fn failed_and_cancelled_outcomes_are_distinct() {
        let f = JobTracker::start(None, false).finalize("failed");
        let c = JobTracker::start(None, false).finalize("cancelled");
        assert_eq!(f.outcome, "failed");
        assert_eq!(c.outcome, "cancelled");
    }
}
