//! How often the output refreshes, as `wp_presentation` is told.

use std::time::Duration;

use smithay::wayland::presentation::Refresh;

/// The refresh a presentation reports for `millihertz`: variable with
/// adaptive sync, where it is the fastest rate.
#[must_use]
pub fn refresh(millihertz: u32, vrr: bool) -> Refresh {
    if millihertz == 0 {
        return Refresh::Unknown;
    }
    let period = Duration::from_nanos(1_000_000_000_000 / u64::from(millihertz));
    if vrr {
        Refresh::variable(period)
    } else {
        Refresh::fixed(period)
    }
}
