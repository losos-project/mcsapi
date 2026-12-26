//! Whether the user is here, or a visible surface says to act as if so.

use smithay::{
    delegate_idle_inhibit, delegate_idle_notify,
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::{
        compositor::get_parent,
        idle_inhibit::IdleInhibitHandler,
        idle_notify::{IdleNotifierHandler, IdleNotifierState},
        seat::WaylandFocus,
    },
};

use super::super::Host;
use mcsapi_shell::{Placement, Shell};

impl<S: Shell + 'static> Host<S> {
    /// Input from the seat: the user is here.
    pub(in crate::host) fn seat_activity(&mut self) {
        self.inputs.idle.notify_activity(&self.seat);
    }

    /// Recomputes whether a visible surface inhibits idling, on a window the
    /// shell lets keep the session awake.
    pub(in crate::host) fn update_idle_inhibit(&mut self, placements: &[Placement]) {
        self.inputs.inhibitors.retain(Resource::is_alive);
        let visible = self.inputs.inhibitors.iter().any(|surface| {
            let mut root = surface.clone();
            while let Some(parent) = get_parent(&root) {
                root = parent;
            }
            let window = self.wayland_window_of(&root).map(|(id, _)| id);
            !Placement::may_sleep(placements, window)
                && self
                    .space
                    .elements()
                    .any(|w| w.wl_surface().is_some_and(|s| *s == root))
        });
        self.inputs.idle.set_is_inhibited(visible);
        if visible != self.inputs.idle_inhibited {
            self.inputs.idle_inhibited = visible;
            self.shell.idle_inhibited(visible);
        }
    }
}

impl<S: Shell + 'static> IdleNotifierHandler for Host<S> {
    fn idle_notifier_state(&mut self) -> &mut IdleNotifierState<Self> {
        &mut self.inputs.idle
    }
}

impl<S: Shell + 'static> IdleInhibitHandler for Host<S> {
    fn inhibit(&mut self, surface: WlSurface) {
        if !self.inputs.inhibitors.contains(&surface) {
            self.inputs.inhibitors.push(surface);
        }
        self.update_idle_inhibit(&self.shell.placements());
    }

    fn uninhibit(&mut self, surface: WlSurface) {
        self.inputs.inhibitors.retain(|s| *s != surface);
        self.update_idle_inhibit(&self.shell.placements());
    }
}

delegate_idle_notify!(@<S: Shell + 'static> Host<S>);
delegate_idle_inhibit!(@<S: Shell + 'static> Host<S>);
