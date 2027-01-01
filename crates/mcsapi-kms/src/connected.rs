//! What the GPU says is plugged in: connectors, modes and refresh rates.

use mcsapi_nearest::Nearest as _;
use mcsapi_shell::{Display, DisplayIdentity, DisplayMode};
use smithay::{
    backend::drm::DrmDevice,
    reexports::drm::control::{
        Device as _, Mode, ModeFlags, ModeTypeFlags, ResourceHandles, connector, crtc,
    },
};

use super::{Result, edid::Edid};

/// A connected display: its connector, every mode it has, its preferred one
/// first, and the CRTCs that can drive it.
pub(super) struct Connected {
    connector: connector::Handle,
    name: String,
    identity: DisplayIdentity,
    modes: Vec<Mode>,
    crtcs: Vec<crtc::Handle>,
}

impl Connected {
    /// Every connected display, in the order the device lists the connectors.
    pub(super) fn all(drm: &DrmDevice) -> Result<Vec<Self>> {
        let resources = drm.resource_handles()?;
        let found = resources
            .connectors()
            .iter()
            .filter_map(|&handle| Self::at(drm, &resources, handle));
        Ok(found.collect())
    }

    fn at(drm: &DrmDevice, resources: &ResourceHandles, handle: connector::Handle) -> Option<Self> {
        // Probed, not cached: a display just plugged in has no modes yet in
        // the kernel's last answer.
        let info = drm.get_connector(handle, true).ok()?;
        if info.state() != connector::State::Connected || info.modes().is_empty() {
            return None;
        }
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
        // An interlaced mode shows each line half the time.
        let mut modes = info.modes().to_vec();
        if modes.iter().any(|m| !Self::interlaced(m)) {
            modes.retain(|m| !Self::interlaced(m));
        }
        modes.sort_by_key(|m| !m.mode_type().contains(ModeTypeFlags::PREFERRED));
        (!crtcs.is_empty()).then(|| Self {
            connector: handle,
            name: format!("{}-{}", info.interface().as_str(), info.interface_id()),
            identity: Self::identity(drm, handle).unwrap_or_default(),
            modes,
            crtcs,
        })
    }

    fn interlaced(mode: &Mode) -> bool {
        mode.flags().contains(ModeFlags::INTERLACE)
    }

    /// What the display says of itself, where it says anything.
    fn identity(drm: &DrmDevice, handle: connector::Handle) -> Option<DisplayIdentity> {
        let properties = drm.get_properties(handle).ok()?;
        let (_, blob) = properties.iter().find(|(property, _)| {
            drm.get_property(**property)
                .is_ok_and(|info| info.name().to_bytes() == b"EDID")
        })?;
        let bytes = drm.get_property_blob(*blob).ok()?;
        Some(Edid::new(&bytes)?.identity())
    }

    /// The display as the shell is told of it.
    pub(super) fn display(&self) -> Display {
        let mut modes: Vec<DisplayMode> = Vec::with_capacity(self.modes.len());
        for mode in self.modes.iter().map(display_mode) {
            if !modes.contains(&mode) {
                modes.push(mode);
            }
        }
        Display::new(self.name.clone(), self.identity.clone(), modes)
    }

    pub(super) fn connector(&self) -> connector::Handle {
        self.connector
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    /// The CRTCs that can drive it.
    pub(super) fn crtcs(&self) -> &[crtc::Handle] {
        &self.crtcs
    }

    /// Leaves out a mode the display refused. Whether it has any other.
    pub(super) fn refuse(&mut self, mode: Mode) -> bool {
        self.modes.retain(|known| *known != mode);
        !self.modes.is_empty()
    }

    /// The device's own mode for the one the shell knows as `mode`.
    pub(super) fn mode(&self, mode: DisplayMode) -> Option<Mode> {
        self.modes.iter().find(|m| display_mode(m) == mode).copied()
    }
}

/// The mode as the shell is told of it.
fn display_mode(mode: &Mode) -> DisplayMode {
    let (width, height) = mode.size();
    DisplayMode::new((width.into(), height.into()), refresh_mhz(mode))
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
