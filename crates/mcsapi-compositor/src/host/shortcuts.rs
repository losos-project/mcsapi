//! `zwp_keyboard_shortcuts_inhibit_manager_v1`: a remote desktop or VM
//! viewer gets the keys the shell would otherwise take, while its window has
//! the keyboard and [`Shell::inhibit_shortcuts`] allows it. An inhibitor on
//! any other window does nothing until that window gets the keyboard, so an
//! app in the background cannot switch the shell's keys off.

use smithay::{
    delegate_keyboard_shortcuts_inhibit,
    input::{Seat, SeatHandler},
    reexports::wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    wayland::keyboard_shortcuts_inhibit::{
        KeyboardShortcutsInhibitHandler, KeyboardShortcutsInhibitState, KeyboardShortcutsInhibitor,
        KeyboardShortcutsInhibitorSeat as _,
    },
};

use super::Host;
use mcsapi_shell::Shell;

#[cfg(test)]
mod tests;

/// The global, and who holds the shortcuts.
pub(super) struct Shortcuts(KeyboardShortcutsInhibitState);

impl Shortcuts {
    pub(super) fn new<S: Shell + 'static>(dh: &DisplayHandle) -> Self {
        Self(KeyboardShortcutsInhibitState::new::<Host<S>>(dh))
    }

    /// Whether `focus`, the surface with the keyboard, holds the shortcuts.
    /// Smithay's own `keyboard_shortcuts_inhibited` counts every surface.
    fn held_by<D: SeatHandler + 'static>(seat: &Seat<D>, focus: &WlSurface) -> bool {
        seat.keyboard_shortcuts_inhibitor_for_surface(focus)
            .is_some_and(|inhibitor| inhibitor.is_active())
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Whether the window with the keyboard holds the shell's shortcuts.
    /// Asked while Smithay has the keyboard locked, so the focus is the one
    /// [`Host::sync`] gave rather than the keyboard's own.
    pub(super) fn shortcuts_inhibited(&self) -> bool {
        self.keyboard_surface
            .as_ref()
            .filter(|focus| self.wayland_window_of(focus).is_some())
            .is_some_and(|focus| Shortcuts::held_by(&self.seat, focus))
    }
}

impl<S: Shell + 'static> KeyboardShortcutsInhibitHandler for Host<S> {
    fn keyboard_shortcuts_inhibit_state(&mut self) -> &mut KeyboardShortcutsInhibitState {
        &mut self.inputs.shortcuts.0
    }

    fn new_inhibitor(&mut self, inhibitor: KeyboardShortcutsInhibitor) {
        let window = self
            .wayland_window_of(inhibitor.wl_surface())
            .map(|(id, _)| id);
        if window.is_some_and(|w| self.shell.inhibit_shortcuts(w)) {
            inhibitor.activate();
        }
    }
}

delegate_keyboard_shortcuts_inhibit!(@<S: Shell + 'static> Host<S>);
