//! Popups of runtime panels and overlays: the menus a panel opens below its
//! strip. They are surfaces of the panel's client, so the pointer must reach
//! them where they hang over windows and the chrome, and a press anywhere
//! else ends them, as the grab a popup asks for would.

use smithay::{
    desktop::{PopupKind, PopupManager, WindowSurfaceType},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

use super::{Host, Layer};
use mcsapi_shell::Shell;

impl<S: Shell + 'static> Host<S> {
    /// The runtime client under the pointer: the one whose popup it is
    /// over, or else the one whose strip it is over.
    pub(super) fn runtime_under(&self) -> Option<&Layer> {
        let popup = self
            .panels
            .layers
            .iter()
            .rev()
            .find(|l| self.layer_popup(l).is_some());
        popup.or_else(|| self.layer_under())
    }

    /// The popup surface of any runtime client under the pointer, and where
    /// its origin is.
    pub(super) fn popup_under(&self) -> Option<(WlSurface, Point<f64, Logical>)> {
        self.panels
            .layers
            .iter()
            .rev()
            .find_map(|l| self.layer_popup(l))
    }

    fn layer_popup(&self, layer: &Layer) -> Option<(WlSurface, Point<f64, Logical>)> {
        let at = self.space.element_location(&layer.window)?;
        let local = self.pointer - at.to_f64();
        let (surface, offset) = layer
            .window
            .surface_under(local, WindowSurfaceType::POPUP)?;
        Some((surface, (offset + at).to_f64()))
    }

    /// [`Host::pointer_on_layer`] for a press, which first ends the popups
    /// of runtime clients unless it is on one of them.
    pub(super) fn pointer_on_layer_at_press(&mut self) -> bool {
        if self.popup_under().is_none() {
            self.dismiss_popups();
        }
        self.pointer_on_layer()
    }

    fn dismiss_popups(&self) {
        for layer in &self.panels.layers {
            let Some(toplevel) = layer.window.toplevel() else {
                continue;
            };
            for (popup, _) in PopupManager::popups_for_surface(toplevel.wl_surface()) {
                if let PopupKind::Xdg(popup) = popup {
                    popup.send_popup_done();
                }
            }
        }
    }
}
