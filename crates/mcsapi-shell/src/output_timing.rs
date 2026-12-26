//! How often the output refreshes, and the frame rates that fit it.

use std::time::Duration;

/// How the output refreshes, passed to [`crate::Shell::frame_interval`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutputTiming {
    /// Refresh rate in millihertz (60 Hz is 60 000).
    pub refresh_mhz: u32,
    /// Whether the output has variable refresh rate (VRR, Adaptive-Sync), so
    /// a frame can be shown whenever it is ready instead of on the next
    /// fixed refresh.
    pub vrr: bool,
}

impl Default for OutputTiming {
    /// 60 Hz without VRR.
    fn default() -> Self {
        Self {
            refresh_mhz: 60_000,
            vrr: false,
        }
    }
}

impl OutputTiming {
    /// One refresh period, the shortest useful frame interval.
    #[must_use]
    pub fn refresh_interval(&self) -> Duration {
        Duration::from_nanos(1_000_000_000_000 / u64::from(self.refresh_mhz.max(1_000)))
    }

    /// The frame interval for at most `fps` frames per second that this
    /// output can show evenly. With VRR that is simply `1/fps` (never faster
    /// than the refresh rate). Without it, frames must land on refreshes, so
    /// it is the shortest whole number of refresh periods that stays at or
    /// under `fps`: for 30 fps, 30 on 60 or 120 Hz, 28.8 on 144 Hz and 27.5
    /// on 165 Hz.
    #[must_use]
    pub fn interval_for(&self, fps: u32) -> Duration {
        let refresh = self.refresh_interval();
        let wanted = Duration::from_nanos(1_000_000_000 / u64::from(fps.max(1)));
        if wanted <= refresh {
            return refresh;
        }
        if self.vrr {
            return wanted;
        }
        // In millihertz, so 120 Hz / 30 fps is exactly 4 refreshes.
        let periods = self
            .refresh_mhz
            .max(1_000)
            .div_ceil(fps.max(1).saturating_mul(1_000));
        refresh * periods
    }

    /// The frame interval for the fewest frames per second this output can
    /// show evenly that is still at least `fps`, or every refresh when the
    /// display is no faster than that. With VRR that is simply `1/fps`.
    /// Without it, the longest whole number of refresh periods that stays
    /// at or over `fps`: for 60 fps, every refresh at 60 or 90 Hz, every
    /// second at 120, 144 (72 fps) or 165 Hz (82.5 fps), every fourth at 240.
    #[must_use]
    pub fn interval_at_least(&self, fps: u32) -> Duration {
        let refresh = self.refresh_interval();
        let wanted = Duration::from_nanos(1_000_000_000 / u64::from(fps.max(1)));
        if wanted <= refresh {
            return refresh;
        }
        if self.vrr {
            return wanted;
        }
        let periods = (self.refresh_mhz.max(1_000) / fps.max(1).saturating_mul(1_000)).max(1);
        refresh * periods
    }
}
