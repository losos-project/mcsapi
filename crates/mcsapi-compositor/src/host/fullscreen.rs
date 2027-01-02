//! Windows that have a whole display to themselves, and what they hide: the
//! windows and panels under one are neither drawn nor told to draw.

use std::sync::atomic::{AtomicBool, Ordering};

use mcsapi::WindowId;
use smithay::{
    desktop::Window,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::State as ToplevelState,
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Point},
    wayland::{compositor::with_states, shell::xdg::ToplevelSurface},
};

use super::Host;
use mcsapi_shell::{ClientRequest, Extent, Placement, Shell};

/// Whether a window asked to be fullscreen before the shell knew it.
#[derive(Default)]
struct AskedEarly(AtomicBool);

impl AskedEarly {
    /// Remembers what `surface` asks now, and says what it asked before.
    fn replace(surface: &WlSurface, on: bool) -> bool {
        with_states(surface, |states| {
            let asked = states.data_map.get_or_insert_threadsafe(Self::default);
            asked.0.swap(on, Ordering::Relaxed)
        })
    }
}

impl<S: Shell + 'static> Host<S> {
    /// A client asks for a whole display, or gives it back. It waits for an
    /// answer, so it gets one whatever the shell decides.
    pub(super) fn fullscreen_asked(&mut self, toplevel: &ToplevelSurface, on: bool) {
        let window = self.wayland_window_of(toplevel.wl_surface());
        let Some((id, _)) = window else {
            AskedEarly::replace(toplevel.wl_surface(), on);
            return;
        };
        self.shell.client_request(id, ClientRequest::Fullscreen(on));
        self.sync();
        if toplevel.is_initial_configure_sent() {
            toplevel.send_configure();
        }
    }

    /// Passes on what a window that is now mapped asked before.
    pub(super) fn fullscreen_asked_early(&mut self, id: WindowId, surface: &WlSurface) {
        if AskedEarly::replace(surface, false) {
            self.shell
                .client_request(id, ClientRequest::Fullscreen(true));
        }
    }

    /// Takes the windows nobody sees off the screen and tells those that
    /// have no place on it. Returns the ones a fullscreen window hides,
    /// except any that the shell shows small or a capture films.
    pub(super) fn hide_windows(&mut self, placements: &[Placement]) -> Vec<WindowId> {
        let mut hidden = if self.shell.wants_window_pictures() {
            Vec::new()
        } else {
            Placement::hidden(placements)
        };
        hidden.retain(|id| !self.screen_capture.films(*id));
        for (id, window) in &self.windows {
            let placed = placements.iter().any(|p| p.window == *id);
            if placed && !hidden.contains(id) {
                continue;
            }
            self.space.unmap_elem(window);
            if let Some(toplevel) = window.toplevel().filter(|_| !placed) {
                toplevel.with_pending_state(|state| {
                    state.states.set(ToplevelState::Suspended);
                });
                if toplevel.is_initial_configure_sent() {
                    toplevel.send_pending_configure();
                }
            }
        }
        hidden
    }

    /// Hides the panels while a fullscreen window is in front of them, unless
    /// one holds the keyboard, as a launcher the person just opened does.
    pub(super) fn hide_panels(&mut self, placements: &[Placement]) {
        let hidden = Placement::fullscreen_on(placements, self.displays.main()).is_some()
            && self.wlr_exclusive_keyboard().is_none();
        self.panels.hide(hidden);
    }

    /// Where the origin of `window` goes: its content at the corner of its
    /// place, and in the middle of a display that it does not fill.
    pub(super) fn origin(window: &Window, placement: &Placement) -> Point<i32, Logical> {
        let content = window.geometry();
        let client = placement.client;
        let left = |has: i32, takes: i32| ((has - takes) / 2).max(0);
        let inset = match placement.extent {
            Extent::Fullscreen if !content.is_empty() => Point::from((
                left(client.size.w, content.size.w),
                left(client.size.h, content.size.h),
            )),
            _ => Point::default(),
        };
        client.loc + inset - content.loc
    }
}
