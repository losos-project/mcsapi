//! How long a thread worked, and how long that took.

use std::time::{Duration, Instant};

use rustix::time::{ClockId, clock_gettime};

/// Started before some work of the thread that asks it.
pub(in crate::host) struct Clock {
    since: Instant,
    worked: Duration,
}

impl Clock {
    pub(in crate::host) fn start() -> Self {
        Self {
            since: Instant::now(),
            worked: Self::now(),
        }
    }

    /// The time since then.
    pub(in crate::host) fn passed(&self) -> Duration {
        self.since.elapsed()
    }

    /// The part of it in which this thread ran, not waited.
    pub(in crate::host) fn worked(&self) -> Duration {
        Self::now().saturating_sub(self.worked)
    }

    fn now() -> Duration {
        clock_gettime(ClockId::ThreadCPUTime)
            .try_into()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
