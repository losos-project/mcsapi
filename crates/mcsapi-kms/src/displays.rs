//! The displays connected, and a surface to scan out to each.

use std::collections::VecDeque;

use smithay::{
    backend::{
        allocator::{Format, Fourcc, Modifier, gbm::GbmAllocator},
        drm::{DrmDeviceFd, GbmBufferedSurface},
    },
    desktop::utils::OutputPresentationFeedback,
    reexports::drm::control::{Mode, connector, crtc},
    utils::{Physical, Rectangle},
};
use tracing::warn;

use super::{Kms, Result};
use mcsapi_scene::held::Held;

/// One display: its connector, the CRTC scanning out to it at its mode, and
/// the surface its frames go through.
pub(super) struct Display {
    connector: connector::Handle,
    pub(super) name: String,
    crtc: crtc::Handle,
    mode: Mode,
    /// What it shows of the scene: a part its own size, or, mirrored, all
    /// of the output's.
    area: Rectangle<i32, Physical>,
    pub(super) surface: GbmBufferedSurface<GbmAllocator<DrmDeviceFd>, ()>,
    /// The frames handed to the surface whose vblank has not come yet,
    /// oldest first. The first waits for its page flip, a second for the
    /// vblank that shows the first.
    pub(super) queued: VecDeque<Queued>,
    /// The numbers of the last frames copied to it, newest first, which say
    /// how old a buffer that comes back is.
    pub(super) shown: VecDeque<u64>,
    /// It could not take the last frame, so it shows an older one.
    pub(super) behind: bool,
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

impl Display {
    /// A display that shows nothing yet.
    pub(super) fn new(
        (connector, name): (connector::Handle, String),
        crtc: crtc::Handle,
        mode: Mode,
        surface: GbmBufferedSurface<GbmAllocator<DrmDeviceFd>, ()>,
    ) -> Self {
        Self {
            connector,
            name,
            crtc,
            mode,
            area: Rectangle::default(),
            surface,
            queued: VecDeque::new(),
            shown: VecDeque::new(),
            behind: false,
            replaced_gamma: None,
        }
    }

    pub(super) fn connector(&self) -> connector::Handle {
        self.connector
    }

    pub(super) fn crtc(&self) -> crtc::Handle {
        self.crtc
    }

    pub(super) fn mode(&self) -> Mode {
        self.mode
    }

    /// What it shows of the scene.
    pub(super) fn area(&self) -> Rectangle<i32, Physical> {
        self.area
    }

    /// Shows `area` of the scene from the next frame on.
    pub(super) fn show(&mut self, area: Rectangle<i32, Physical>) {
        self.area = area;
        self.shown.clear();
    }

    /// Has the surface show another mode.
    pub(super) fn change_mode(&mut self, mode: Mode) -> Result {
        self.surface.use_mode(mode)?;
        self.mode = mode;
        self.start_over();
        Ok(())
    }

    /// Forgets the frames whose vblank will not come, or not as this display
    /// was: the seat was away, or the mode changed.
    pub(super) fn start_over(&mut self) {
        self.surface.reset_buffers();
        self.queued.clear();
        self.shown.clear();
    }

    /// Its planes disabled and DPMS off.
    pub(super) fn turn_off(&mut self) {
        if let Err(e) = self.surface.surface().clear() {
            warn!(connector = self.name, error = %e, "cannot turn the display off");
        }
        self.start_over();
    }
}

impl Kms {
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
