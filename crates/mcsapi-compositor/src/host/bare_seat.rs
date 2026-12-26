//! The bare seat's events: input, vblanks, VT switches and displays.

use smithay::{
    backend::{drm::DrmEvent, session::Event as SessionEvent, udev::UdevEvent},
    reexports::calloop::LoopHandle,
};

use super::{Host, Result, backend::Backend};
use mcsapi_kms::Sources;
use mcsapi_shell::Shell;

/// Follows the seat's input, vblanks, VT switches and displays.
pub(super) fn watch<S: Shell + 'static>(
    handle: &LoopHandle<'static, Host<S>>,
    sources: Sources,
) -> Result {
    handle.insert_source(sources.input, |event, (), host| {
        host.input(event);
        host.run_commands();
    })?;
    handle.insert_source(sources.drm, |event, metadata, host| match event {
        DrmEvent::VBlank(crtc) => {
            let now = host.timing.clock.now();
            if let Backend::Kms(k) = &mut host.backend {
                k.vblank(crtc, metadata.take(), now);
            }
        }
        DrmEvent::Error(e) => tracing::error!(error = %e, "DRM error"),
    })?;
    handle.insert_source(sources.session, |event, (), host| {
        host.redraw.dirty = true;
        if let Backend::Kms(k) = &mut host.backend {
            match event {
                SessionEvent::PauseSession => k.pause(),
                SessionEvent::ActivateSession => {
                    k.resume();
                    host.follow_displays();
                }
            }
        }
    })?;
    // A display plugged in or out shows up as a change of its GPU.
    handle.insert_source(sources.udev, |event, (), host| {
        if let UdevEvent::Changed { .. } = event
            && let Backend::Kms(k) = &mut host.backend
        {
            k.rescan();
            host.follow_displays();
        }
    })?;
    Ok(())
}

impl<S: Shell + 'static> Host<S> {
    /// Follows the display that is the output on the bare seat, after a
    /// display was plugged in or out: its size and refresh rate.
    #[cfg(feature = "kms")]
    fn follow_displays(&mut self) {
        self.redraw.dirty = true;
        let Backend::Kms(k) = &self.backend else {
            return;
        };
        let (size, refresh) = (k.size(), k.refresh_mhz());
        self.refresh_mhz = refresh;
        if self
            .output
            .current_mode()
            .is_none_or(|m| m.size != size || i32::try_from(refresh) != Ok(m.refresh))
        {
            self.resize_output(size);
        }
    }
}
