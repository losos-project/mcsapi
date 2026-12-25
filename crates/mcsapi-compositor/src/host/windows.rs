//! Finding, naming and closing windows, and taking on new ones.

use mcsapi::WindowId;
use smithay::{
    desktop::Window,
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
};

use super::{Host, client::sandbox_of, panels::Layer};
use crate::{Role, Shell};

impl<S: Shell + 'static> Host<S> {
    /// Starts managing a toplevel on its initial commit, when its app ID and
    /// title are known, so the first configure already has its final size.
    pub(super) fn manage_on_first_commit(&mut self, surface: &WlSurface) {
        let Some(i) = self
            .unmanaged
            .iter()
            .position(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface))
        else {
            return;
        };
        let window = self.unmanaged.remove(i);
        let Some(toplevel) = window.toplevel().cloned() else {
            return;
        };
        if let Some(role) = self.role_of(surface).filter(|r| *r != Role::App) {
            self.layers.push(Layer { window, role });
            self.sync();
            if !toplevel.is_initial_configure_sent() {
                toplevel.send_configure();
            }
            return;
        }
        let (app_id, title) = with_states(surface, |states| {
            states
                .data_map
                .get::<XdgToplevelSurfaceData>()
                .and_then(|d| d.lock().ok())
                .map(|d| (d.app_id.clone(), d.title.clone()))
                .unwrap_or_default()
        });
        let id = self.shell.map_window(
            app_id.as_deref().unwrap_or("app"),
            title.as_deref().unwrap_or_default(),
        );
        if let Some(sandbox) = sandbox_of(surface) {
            self.shell.window_sandbox(id, &sandbox);
        }
        // From the socket's peer credentials, which the client can't make
        // up: what a report on a hung window reads, and what force quitting
        // it signals.
        if let Some(pid) = surface
            .client()
            .and_then(|c| c.get_credentials(&self.display).ok())
            .and_then(|c| u32::try_from(c.pid).ok())
        {
            self.shell.window_process(id, pid);
        }
        self.windows.insert(id, window);
        self.window_mapped(id, &toplevel);
        self.sync();
        if !toplevel.is_initial_configure_sent() {
            toplevel.send_configure();
        }
        self.run_commands();
    }

    pub(super) fn close(&mut self, window: WindowId) {
        if let Some(toplevel) = self.windows.get(&window).and_then(|w| w.toplevel()) {
            toplevel.send_close();
        }
    }

    pub(super) fn wayland_window_of(&self, surface: &WlSurface) -> Option<(WindowId, &Window)> {
        self.windows
            .iter()
            .find(|(_, w)| w.toplevel().is_some_and(|t| t.wl_surface() == surface))
            .map(|(id, w)| (*id, w))
    }

    /// A window's title and app ID, as its client reports them.
    pub(super) fn window_label(&self, window: WindowId) -> (String, String) {
        self.windows
            .get(&window)
            .map(Self::names)
            .unwrap_or_default()
    }

    /// The topmost window whose content is under the pointer.
    pub(super) fn content_under(&self) -> Option<WindowId> {
        let (x, y) = self.point();
        self.shell
            .placements()
            .into_iter()
            .rev()
            .find(|p| {
                let g = p.frame;
                x >= g.loc.x && y >= g.loc.y && x < g.loc.x + g.size.w && y < g.loc.y + g.size.h
            })
            .filter(|p| {
                let g = p.client;
                x >= g.loc.x && y >= g.loc.y && x < g.loc.x + g.size.w && y < g.loc.y + g.size.h
            })
            .map(|p| p.window)
    }
}
