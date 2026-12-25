//! The seat and the displays given up, taken back, and turned off.

use smithay::backend::session::Session;
use tracing::{error, warn};

use super::Kms;
use crate::host::held::Held;

impl Kms {
    /// The seat moved to another VT: let go of the GPU and input devices.
    pub(crate) fn pause(&mut self) {
        self.active = false;
        self.libinput.suspend();
        self.drm.pause();
    }

    /// The seat came back: take the devices again, follow any display
    /// plugged in or out while away, and redraw everything.
    pub(crate) fn resume(&mut self) {
        self.active = true;
        if let Err(e) = self.drm.activate(false) {
            error!(error = %e, "cannot take the display back");
        }
        if self.libinput.resume().is_err() {
            error!("cannot take the input devices back");
        }
        for display in &mut self.displays {
            // Buffers queued before the switch never flipped; start clean.
            display.surface.reset_buffers();
            // Their vblank will not come either. The GPU finished those
            // frames while the seat was away, so their clients' buffers can
            // go back.
            display.queued.clear();
        }
        self.in_flight = Held::default();
        self.rescan();
    }

    /// Turns the displays off, their planes disabled and DPMS off, or back
    /// on, which happens with the next frame's commit.
    pub(crate) fn set_power(&mut self, on: bool) {
        if on == self.powered {
            return;
        }
        self.powered = on;
        if !on {
            for display in &mut self.displays {
                if let Err(e) = display.surface.surface().clear() {
                    warn!(error = %e, "cannot turn the display off");
                }
                // No vblank comes for frames queued before, as on a VT
                // switch.
                display.surface.reset_buffers();
                display.queued.clear();
            }
        }
    }

    /// Ctrl+Alt+F1–F12.
    pub(crate) fn change_vt(&mut self, vt: i32) {
        if let Err(e) = self.session.change_vt(vt) {
            warn!(vt, error = %e, "cannot switch VT");
        }
    }
}
