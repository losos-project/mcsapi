//! What the GPU says is plugged in: connectors, modes and refresh rates.

use mcsapi_nearest::Nearest as _;
use smithay::{
    backend::drm::DrmDevice,
    reexports::drm::control::{Device as _, Mode, ModeTypeFlags, connector, crtc},
};

use super::Result;

/// A connected display: its connector, its preferred mode (else its first),
/// and the CRTCs that can drive it.
pub(super) struct Connected {
    pub(super) connector: connector::Handle,
    pub(super) mode: Mode,
    pub(super) crtcs: Vec<crtc::Handle>,
}

/// Every connected display, in the order the device lists the connectors.
pub(super) fn connected(drm: &DrmDevice) -> Result<Vec<Connected>> {
    let resources = drm.resource_handles()?;
    let mut found = Vec::new();
    for &handle in resources.connectors() {
        // Probed, not cached: a display just plugged in has no modes yet in
        // the kernel's last answer.
        let Ok(info) = drm.get_connector(handle, true) else {
            continue;
        };
        if info.state() != connector::State::Connected || info.modes().is_empty() {
            continue;
        }
        let mode = *info
            .modes()
            .iter()
            .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
            .unwrap_or(&info.modes()[0]);
        let mut crtcs = Vec::new();
        for encoder in info.encoders() {
            let Ok(encoder) = drm.get_encoder(*encoder) else {
                continue;
            };
            for crtc in resources.filter_crtcs(encoder.possible_crtcs()) {
                if !crtcs.contains(&crtc) {
                    crtcs.push(crtc);
                }
            }
        }
        if !crtcs.is_empty() {
            found.push(Connected {
                connector: handle,
                mode,
                crtcs,
            });
        }
    }
    Ok(found)
}

pub(super) fn refresh_mhz(mode: &Mode) -> u32 {
    refresh_from_timings(
        mode.clock(),
        mode.hsync().2,
        mode.vsync().2,
        mode.vrefresh(),
    )
}

/// The refresh rate in millihertz from a mode's pixel clock (kHz) and
/// totals; `vrefresh` is rounded to whole hertz, the timings are exact.
fn refresh_from_timings(clock_khz: u32, htotal: u16, vtotal: u16, vrefresh: u32) -> u32 {
    let total = u64::from(htotal) * u64::from(vtotal);
    if total == 0 {
        return vrefresh.max(1) * 1000;
    }
    (u64::from(clock_khz) * 1_000_000 / total).nearest()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_from_the_mode_timings() {
        // 1920x1080@60 (CEA): 148.5 MHz over 2200 x 1125.
        assert_eq!(refresh_from_timings(148_500, 2200, 1125, 60), 60_000);
        // 59.94 Hz shows up as 59 or 60 in vrefresh, exactly here.
        assert_eq!(refresh_from_timings(148_352, 2200, 1125, 60), 59_940);
        assert_eq!(refresh_from_timings(0, 0, 0, 75), 75_000);
    }
}
