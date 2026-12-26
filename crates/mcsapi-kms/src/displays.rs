//! The displays connected, and a surface to scan out to each.

use std::collections::VecDeque;

use smithay::{
    backend::{
        allocator::{Format, Fourcc, Modifier, gbm::GbmAllocator},
        drm::{DrmDeviceFd, GbmBufferedSurface},
    },
    desktop::utils::OutputPresentationFeedback,
    reexports::drm::control::{Mode, connector, crtc},
};
use tracing::{info, warn};

use super::{
    Kms, Result,
    connected::{connected, refresh_mhz},
};
use mcsapi_scene::held::Held;

/// One display: its connector, the CRTC scanning out to it at its mode, and
/// the surface its frames go through.
pub(super) struct Display {
    pub(super) connector: connector::Handle,
    pub(super) crtc: crtc::Handle,
    pub(super) mode: Mode,
    pub(super) surface: GbmBufferedSurface<GbmAllocator<DrmDeviceFd>, ()>,
    /// The frames handed to the surface whose vblank has not come yet,
    /// oldest first. The first waits for its page flip, a second for the
    /// vblank that shows the first.
    pub(super) queued: VecDeque<Queued>,
    /// The gamma ramp a `zwlr_gamma_control_v1` client replaced, to put
    /// back when it lets go: red, then green, then blue.
    pub(super) replaced_gamma: Option<Vec<u16>>,
}

/// A frame handed to a display's surface: the client surfaces it drew, and
/// their presentation feedback, on the output's display only. Dropping it
/// discards the feedback.
pub(super) struct Queued {
    pub(super) elements: Held,
    pub(super) feedback: Option<OutputPresentationFeedback>,
}

impl Kms {
    /// Follows the displays connected now: drives each new one, lets go of
    /// each one gone, and makes the first one left the output if the
    /// output's own display went. Only while the seat is ours; `resume`
    /// looks again.
    pub fn rescan(&mut self) {
        if !self.active {
            return;
        }
        let connected = match connected(&self.drm) {
            Ok(connected) => connected,
            Err(e) => {
                warn!(error = %e, "cannot list the displays");
                return;
            }
        };
        let output = self.displays.first().map(|d| d.connector);
        self.displays.retain(|d| {
            let kept = connected.iter().any(|c| c.connector == d.connector);
            if !kept {
                info!(connector = ?d.connector, "display unplugged");
            }
            kept
        });
        for found in connected {
            if self.displays.iter().any(|d| d.connector == found.connector) {
                continue;
            }
            let Some(&crtc) = found
                .crtcs
                .iter()
                .find(|crtc| self.displays.iter().all(|d| d.crtc != **crtc))
            else {
                warn!(connector = ?found.connector, "no CRTC left to drive this display");
                continue;
            };
            match self.surface(crtc, found.mode, found.connector) {
                Ok(surface) => {
                    let (w, h) = found.mode.size();
                    info!(connector = ?found.connector, w, h, "display connected");
                    self.displays.push(Display {
                        connector: found.connector,
                        crtc,
                        mode: found.mode,
                        surface,
                        queued: VecDeque::new(),
                        replaced_gamma: None,
                    });
                }
                Err(e) => {
                    warn!(connector = ?found.connector, error = %e, "cannot drive this display");
                }
            }
        }
        if let Some(first) = self.displays.first() {
            if output != Some(first.connector) {
                info!(connector = ?first.connector, "the output's display");
            }
            let (w, h) = first.mode.size();
            self.size = (i32::from(w), i32::from(h)).into();
            self.refresh_mhz = refresh_mhz(&first.mode);
        }
    }

    /// A surface scanning out through `crtc` to `connector` at `mode`.
    ///
    /// The scanout buffers are allocated with a modifier both the plane and
    /// the renderer list, and Smithay test-commits one before taking it. A
    /// driver can still list a modifier its display engine refuses for this
    /// mode, so, as Smithay's own `DrmOutputManager` does, try again with the
    /// implicit modifier only, leaving the layout to the driver's GBM, which
    /// knows the buffer is for scanout.
    pub(super) fn surface(
        &mut self,
        crtc: crtc::Handle,
        mode: Mode,
        connector: connector::Handle,
    ) -> Result<GbmBufferedSurface<GbmAllocator<DrmDeviceFd>, ()>> {
        match GbmBufferedSurface::new(
            self.drm.create_surface(crtc, mode, &[connector])?,
            self.allocator.clone(),
            COLOR_FORMATS,
            self.formats.iter().copied(),
        ) {
            Ok(surface) => Ok(surface),
            Err(e) => {
                warn!(error = %e, "no scanout buffer with explicit modifiers, trying implicit");
                Ok(GbmBufferedSurface::new(
                    self.drm.create_surface(crtc, mode, &[connector])?,
                    self.allocator.clone(),
                    COLOR_FORMATS,
                    implicit(self.formats.iter().copied()),
                )?)
            }
        }
    }
}

/// The scanout formats to try, in order.
const COLOR_FORMATS: &[Fourcc] = &[Fourcc::Argb8888, Fourcc::Xrgb8888];

/// The formats among `formats` that leave the layout to the driver.
fn implicit(formats: impl IntoIterator<Item = Format>) -> impl Iterator<Item = Format> {
    formats
        .into_iter()
        .filter(|f| f.modifier == Modifier::Invalid)
}
