//! Pure observation policy. No runtime, daemon calls, or mutation authority.
//! A caller still owns the worker and the existing serialized read gate.

use std::time::{Duration, Instant};

const MIN_REFRESH_INTERVAL: Duration = Duration::from_millis(500);
const STABLE_WINDOW: Duration = Duration::from_secs(15);
const MAX_BACKOFF_SECONDS: u64 = 30;
const HEALTHY_SAFETY_INTERVAL: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WatchId(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchExit {
    Closed,
    Retryable,
    Unsupported,
    Cancelled,
    Unconfirmed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Watch {
    Idle,
    Active { id: WatchId, started: Instant },
    Disabled,
    Unconfirmed,
}

/// One dirty bit coalesces arbitrarily many invalidations. A matching worker
/// completion is required before another subscription can start. An uncertain
/// cleanup disables automatic restart for the lifetime of this coordinator.
pub struct ObservationSchedule {
    watch: Watch,
    generation: u64,
    next_watch: Instant,
    failures: u32,
    dirty: bool,
    next_refresh: Instant,
    last_safety: Instant,
    observed_signal: bool,
}

impl ObservationSchedule {
    pub fn new(now: Instant) -> Self {
        Self {
            watch: Watch::Idle,
            generation: 0,
            next_watch: now,
            failures: 0,
            dirty: false,
            next_refresh: now,
            last_safety: now,
            observed_signal: false,
        }
    }

    pub fn begin_watch(&mut self, now: Instant) -> Option<WatchId> {
        if self.watch != Watch::Idle || now < self.next_watch {
            return None;
        }
        self.generation = self.generation.checked_add(1)?;
        let id = WatchId(self.generation);
        self.watch = Watch::Active { id, started: now };
        self.observed_signal = false;
        Some(id)
    }

    /// Notifications are invalidations, never authorization or inventory.
    /// No event payload is retained. Stale generations cannot request reads.
    pub fn signal(&mut self, id: WatchId) -> bool {
        if !matches!(self.watch, Watch::Active { id: active, .. } if active == id) {
            return false;
        }
        self.dirty = true;
        self.observed_signal = true;
        true
    }

    /// Only the worker owner may report exit. The policy cannot establish
    /// process cleanup itself. Unsupported/cancelled watches stay disabled;
    /// unconfirmed cleanup must not be retried.
    pub fn finish_watch(&mut self, id: WatchId, exit: WatchExit, now: Instant) -> bool {
        let Watch::Active {
            id: active,
            started,
        } = self.watch
        else {
            return false;
        };
        if active != id {
            return false;
        }
        self.dirty = true;
        self.observed_signal = false;
        self.watch = match exit {
            WatchExit::Unsupported | WatchExit::Cancelled => Watch::Disabled,
            WatchExit::Unconfirmed => Watch::Unconfirmed,
            WatchExit::Closed | WatchExit::Retryable => {
                if now.saturating_duration_since(started) >= STABLE_WINDOW {
                    self.failures = 0;
                }
                let delay = (1_u64 << self.failures.min(5)).min(MAX_BACKOFF_SECONDS);
                self.failures = self.failures.saturating_add(1);
                self.next_watch = now + Duration::from_secs(delay);
                Watch::Idle
            }
        };
        true
    }

    /// Safety polling and manual refresh coordination remain external.
    /// This method consumes a pending invalidation only when the existing
    /// read/action/authorization gate permits a fresh observation.
    pub fn take_refresh(&mut self, now: Instant, read_allowed: bool) -> bool {
        if !read_allowed || !self.dirty || now < self.next_refresh {
            return false;
        }
        self.dirty = false;
        self.next_refresh = now + MIN_REFRESH_INTERVAL;
        true
    }

    /// Called on the existing five-second clock with the Devices gate open.
    /// A received signal is not proof of liveness between notifications.
    pub fn take_safety_read(&mut self, now: Instant, allowed: bool) -> bool {
        if !allowed {
            return false;
        }
        if self.observed_signal
            && now.saturating_duration_since(self.last_safety) < HEALTHY_SAFETY_INTERVAL
        {
            return false;
        }
        self.last_safety = now;
        true
    }

    /// A dispatch failure must not lose a consumed invalidation.
    pub fn restore_refresh(&mut self) {
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_bursts_coalesce_and_busy_reads_do_not_lose_changes() {
        let now = Instant::now();
        let mut schedule = ObservationSchedule::new(now);
        let id = schedule.begin_watch(now).unwrap();
        assert!(schedule.begin_watch(now).is_none());
        for _ in 0..10_000 {
            assert!(schedule.signal(id));
        }
        assert!(!schedule.take_refresh(now, false));
        assert!(schedule.take_refresh(now, true));
        assert!(!schedule.take_refresh(now, true));
        assert!(schedule.signal(id));
        assert!(!schedule.take_refresh(now, true));
        let later = now + MIN_REFRESH_INTERVAL;
        assert!(!schedule.take_refresh(later, false));
        assert!(schedule.take_refresh(later, true));
        assert!(!schedule.take_refresh(later, true));
    }

    #[test]
    fn dispatch_failure_restores_invalidation_without_bypassing_throttle() {
        let now = Instant::now();
        let mut schedule = ObservationSchedule::new(now);
        let id = schedule.begin_watch(now).unwrap();
        assert!(schedule.signal(id));
        assert!(schedule.take_refresh(now, true));
        schedule.restore_refresh();
        assert!(!schedule.take_refresh(now, true));
        assert!(schedule.take_refresh(now + MIN_REFRESH_INTERVAL, true));
    }

    #[test]
    fn retry_backoff_is_bounded_and_initial_signal_does_not_reset_it() {
        let mut now = Instant::now();
        let mut schedule = ObservationSchedule::new(now);
        for seconds in [1, 2, 4, 8, 16, 30, 30] {
            let id = schedule.begin_watch(now).unwrap();
            assert!(schedule.signal(id));
            assert!(schedule.finish_watch(id, WatchExit::Retryable, now));
            assert!(schedule.begin_watch(now).is_none());
            now += Duration::from_secs(seconds);
            assert!(
                schedule
                    .begin_watch(now - Duration::from_millis(1))
                    .is_none()
            );
        }
        let id = schedule.begin_watch(now).unwrap();
        now += STABLE_WINDOW;
        assert!(schedule.finish_watch(id, WatchExit::Closed, now));
        assert!(schedule.begin_watch(now).is_none());
        assert!(schedule.begin_watch(now + Duration::from_secs(1)).is_some());
    }

    #[test]
    fn stale_worker_cannot_invalidate_or_release_new_watch() {
        let now = Instant::now();
        let mut schedule = ObservationSchedule::new(now);
        let first = schedule.begin_watch(now).unwrap();
        assert!(schedule.finish_watch(first, WatchExit::Closed, now));
        assert!(schedule.take_refresh(now, true));
        let later = now + Duration::from_secs(1);
        let second = schedule.begin_watch(later).unwrap();
        assert_ne!(first, second);
        assert!(!schedule.signal(first));
        assert!(!schedule.finish_watch(first, WatchExit::Closed, later));
        assert!(schedule.begin_watch(later).is_none());
        assert!(!schedule.take_refresh(later, true));
        assert!(schedule.signal(second));
        assert!(schedule.take_refresh(later, true));
    }

    #[test]
    fn safety_poll_slows_only_after_current_watch_signal() {
        let now = Instant::now();
        let mut schedule = ObservationSchedule::new(now);
        let id = schedule.begin_watch(now).unwrap();
        let tick = now + Duration::from_secs(5);
        assert!(schedule.take_safety_read(tick, true));
        assert!(schedule.signal(id));
        let due = tick + HEALTHY_SAFETY_INTERVAL;
        assert!(!schedule.take_safety_read(due - Duration::from_secs(1), true));
        assert!(!schedule.take_safety_read(due, false));
        assert!(schedule.take_safety_read(due, true));
        assert!(schedule.finish_watch(id, WatchExit::Closed, due));
        assert!(schedule.take_safety_read(due + Duration::from_secs(5), true));
        let next = schedule.begin_watch(due + Duration::from_secs(5)).unwrap();
        assert!(!schedule.signal(id));
        assert!(schedule.take_safety_read(due + Duration::from_secs(10), true));
        assert!(schedule.signal(next));
        assert!(!schedule.take_safety_read(due + Duration::from_secs(15), true));
    }

    #[test]
    fn terminal_and_uncertain_exits_disable_restarts_but_allow_refresh() {
        for exit in [
            WatchExit::Unsupported,
            WatchExit::Cancelled,
            WatchExit::Unconfirmed,
        ] {
            let now = Instant::now();
            let mut schedule = ObservationSchedule::new(now);
            let id = schedule.begin_watch(now).unwrap();
            assert!(schedule.finish_watch(id, exit, now));
            let later = now + Duration::from_secs(60);
            assert!(schedule.begin_watch(later).is_none());
            assert!(!schedule.signal(id));
            assert!(!schedule.finish_watch(id, WatchExit::Closed, later));
            assert!(schedule.take_refresh(later, true));
        }
    }
}
