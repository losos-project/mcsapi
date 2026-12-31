//! Where on the session bus apps have menus, which the shell is told of.

use mcsapi::WindowId;
use mcsapi_protocols::bus_menu::{
    BusMenus, BusMenusHandler, GtkShell1, GtkSurface1, OrgKdeKwinAppmenu, OrgKdeKwinAppmenuManager,
};
use mcsapi_shell::{Shell, WindowHint};
use smithay::reexports::wayland_server::{
    Weak, delegate_dispatch, delegate_global_dispatch, protocol::wl_surface::WlSurface,
};

use super::Host;

impl<S: Shell + 'static> Host<S> {
    /// Tells the shell where a new window has said its menus are.
    pub(super) fn hint_bus_menu(&mut self, window: WindowId, surface: &WlSurface) {
        if let Some(menu) = BusMenus::of(surface) {
            self.shell
                .window_hint(window, WindowHint::BusMenu(Some(menu)));
        }
    }
}

impl<S: Shell + 'static> BusMenusHandler for Host<S> {
    fn bus_menu_changed(&mut self, surface: &WlSurface) {
        if let Some((window, _)) = self.wayland_window_of(surface) {
            let menu = BusMenus::of(surface);
            self.shell.window_hint(window, WindowHint::BusMenu(menu));
        }
    }

    fn gtk_bell(&mut self, surface: Option<WlSurface>) {
        let window = surface.and_then(|surface| self.wayland_window_of(&surface));
        let window = window.map(|(window, _)| window);
        self.shell.bell(window);
    }
}

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [OrgKdeKwinAppmenuManager: ()] => BusMenus);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [OrgKdeKwinAppmenuManager: ()] => BusMenus);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [OrgKdeKwinAppmenu: Weak<WlSurface>] => BusMenus);

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [GtkShell1: ()] => BusMenus);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [GtkShell1: ()] => BusMenus);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [GtkSurface1: Weak<WlSurface>] => BusMenus);
