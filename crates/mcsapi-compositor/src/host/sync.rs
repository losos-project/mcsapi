//! Bringing clients and the keyboard in line with what the shell shows.

use smithay::{
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State as ToplevelState,
    utils::SERIAL_COUNTER,
};

use super::{Host, pointer::Route};
use mcsapi_protocols::{
    capture::Captures, foreign::Foreign, input_method::InputMethod, output_config::OutputConfig,
    workspaces::Workspaces,
};
use mcsapi_shell::{Edge, Extent, Shell};

impl<S: Shell + 'static> Host<S> {
    /// Pushes placements to toplevels and the space, and syncs keyboard focus.
    pub(super) fn sync(&mut self) {
        let placements = self.shell.placements();
        let hidden = self.hide_windows(&placements);
        // The window a press went to, taken away mid-press (a lock screen
        // hiding everything, a workspace switch), must not keep receiving
        // the rest of that press through the click grab. A press on a
        // window that stays is left alone.
        if let Some(Route::Content(Some(id))) = self.routing.route
            && (hidden.contains(&id) || !placements.iter().any(|p| p.window == id))
        {
            self.cancel_pointer_route();
        }
        for p in &placements {
            let Some(window) = self.windows.get(&p.window) else {
                continue;
            };
            if let Some(toplevel) = window.toplevel() {
                toplevel.with_pending_state(|state| {
                    state.size = Some(p.client.size);
                    let edges = p.tiled;
                    for (s, on) in [
                        (ToplevelState::TiledLeft, edges.has(Edge::Left)),
                        (ToplevelState::TiledRight, edges.has(Edge::Right)),
                        (ToplevelState::TiledTop, edges.has(Edge::Top)),
                        (ToplevelState::TiledBottom, edges.has(Edge::Bottom)),
                        (ToplevelState::Maximized, p.extent == Extent::Maximized),
                        (ToplevelState::Fullscreen, p.extent == Extent::Fullscreen),
                        (ToplevelState::Activated, p.focused),
                        (ToplevelState::Suspended, hidden.contains(&p.window)),
                    ] {
                        if on {
                            state.states.set(s);
                        } else {
                            state.states.unset(s);
                        }
                    }
                });
                toplevel.send_pending_configure();
            }
            if hidden.contains(&p.window) {
                continue;
            }
            self.space
                .map_element(window.clone(), Self::origin(window, p), false);
            self.space.raise_element(window, false);
        }

        self.hide_panels(&placements);
        self.arrange_layers();

        // The keyboard goes to an overlay while one is mapped, then to a
        // layer surface that holds it exclusively, then to a panel or layer
        // surface that was clicked, then to the shell's focused window.
        let focused = self.shell.focused();
        self.keyboard_focus = focused;
        let layer = self
            .overlay()
            .and_then(|l| l.window.toplevel())
            .map(|t| t.wl_surface().clone())
            .or_else(|| self.wlr_exclusive_keyboard())
            .or_else(|| self.panels.focus.clone());
        let surface = if self.lock.locked {
            self.lock.keyboard(self.pointer)
        } else {
            layer.or_else(|| {
                focused
                    .and_then(|id| self.windows.get(&id)?.toplevel())
                    .map(|t| t.wl_surface().clone())
            })
        };
        if surface != self.keyboard_surface {
            self.keyboard_surface.clone_from(&surface);
            if let Some(keyboard) = self.seat.get_keyboard() {
                keyboard.set_focus(self, surface, SERIAL_COUNTER.next_serial());
            }
        }
        self.update_idle_inhibit(&placements);
        Foreign::update(self);
        Workspaces::update(self);
        Captures::update_sessions(self);
        InputMethod::place_popups(self);
        OutputConfig::update(self);
    }
}
