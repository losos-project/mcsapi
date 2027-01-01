//! Following the displays plugged in and out, arranged as the shell wants.

use smithay::reexports::drm::control::{Mode, connector};
use tracing::{info, warn};

use super::{
    Kms,
    connected::{Connected, refresh_mhz},
    displays::Display,
};
use mcsapi_shell::DisplayLayout;

/// A display that could not be driven as it was arranged.
struct Refused {
    connector: connector::Handle,
    mode: Mode,
}

impl Kms {
    /// Arranges the displays as `layout` says from now on.
    pub fn set_layout(&mut self, layout: DisplayLayout) {
        self.layout = layout;
        self.rescan();
    }

    /// Every display connected, the output's first and those turned off last.
    #[must_use]
    pub fn displays(&self) -> &[mcsapi_shell::Display] {
        &self.arranged
    }

    /// Follows the displays connected now: drives each new one, lets go of
    /// each one gone or turned off, and arranges them as the layout says.
    /// Only while the seat is ours; `resume` looks again.
    pub fn rescan(&mut self) {
        if !self.active {
            return;
        }
        let mut connected = match Connected::all(&self.drm) {
            Ok(connected) => connected,
            Err(e) => {
                warn!(error = %e, "cannot list the displays");
                return;
            }
        };
        // A mode a display refuses is not offered again until the next look.
        loop {
            let displays = connected.iter().map(Connected::display).collect();
            self.arranged = self.layout.arrange(displays);
            let Err(refused) = self.drive(&connected) else {
                break;
            };
            connected.retain_mut(|display| {
                display.connector() != refused.connector || display.refuse(refused.mode)
            });
        }
        if let Some(first) = self.displays.first() {
            self.refresh_mhz = refresh_mhz(&first.mode());
            let size = DisplayLayout::bounds(&self.arranged).size;
            self.size = (size.w, size.h).into();
        }
    }

    /// Drives the `connected` displays as they are arranged.
    fn drive(&mut self, connected: &[Connected]) -> std::result::Result<(), Refused> {
        let arranged = self.arranged.clone();
        let on = |name: &str| {
            arranged
                .iter()
                .any(|d| d.connector() == name && d.area().is_some())
        };
        self.displays.retain_mut(|display| {
            let kept = on(&display.name);
            if !kept {
                let connector = &display.name;
                info!(connector, "display unplugged or turned off");
                display.turn_off();
            }
            kept
        });
        for (place, wanted) in arranged.iter().enumerate() {
            let found = connected.iter().find(|c| c.name() == wanted.connector());
            let (Some(area), Some(found)) = (wanted.area(), found) else {
                continue;
            };
            let Some(mode) = found.mode(wanted.mode()) else {
                continue;
            };
            let at = match self.displays.iter().position(|d| d.name == found.name()) {
                Some(at) => {
                    self.change_mode(at, mode)?;
                    at
                }
                None if self.light_up(found, mode)? => self.displays.len() - 1,
                None => continue,
            };
            self.displays[at].show(area.to_physical(1));
            let display = self.displays.remove(at);
            self.displays
                .insert(place.min(self.displays.len()), display);
        }
        Ok(())
    }

    /// Shows `mode` on the display at `at`, unless it does already.
    fn change_mode(&mut self, at: usize, mode: Mode) -> std::result::Result<(), Refused> {
        let display = &mut self.displays[at];
        if display.mode() == mode {
            return Ok(());
        }
        let (w, h) = mode.size();
        let connector = display.name.clone();
        if let Err(e) = display.change_mode(mode) {
            warn!(connector, w, h, error = %e, "the display refused this mode");
            return Err(Refused {
                connector: display.connector(),
                mode,
            });
        }
        info!(connector, w, h, "mode changed");
        Ok(())
    }

    /// Starts to drive a display; `false` where no CRTC is left for it.
    fn light_up(&mut self, found: &Connected, mode: Mode) -> std::result::Result<bool, Refused> {
        let Some(&crtc) = found
            .crtcs()
            .iter()
            .find(|crtc| self.displays.iter().all(|d| d.crtc() != **crtc))
        else {
            warn!(
                connector = found.name(),
                "no CRTC left to drive this display"
            );
            return Ok(false);
        };
        let (w, h) = mode.size();
        match self.surface(crtc, mode, found.connector()) {
            Ok(surface) => {
                info!(connector = found.name(), w, h, "display connected");
                let named = (found.connector(), found.name().to_owned());
                self.displays.push(Display::new(named, crtc, mode, surface));
                Ok(true)
            }
            Err(e) => {
                warn!(connector = found.name(), w, h, error = %e, "cannot drive this display");
                Err(Refused {
                    connector: found.connector(),
                    mode,
                })
            }
        }
    }
}
