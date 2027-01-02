//! What is under the pointer among the layers, and what a press there does.

use smithay::{
    desktop::{LayerSurface, WindowSurfaceType, layer_map_for_output},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
    wayland::shell::wlr_layer::Layer as WlrLayer,
};

use super::super::{Host, Layer};
use mcsapi_shell::{Role, Shell};

/// What a layer client under the pointer is.
enum Hit<'a> {
    /// An input method's popup (see `input_method`).
    InputPopup,
    /// A runtime panel or overlay.
    Runtime(&'a Layer),
    /// A layer-shell surface on this layer.
    Wlr(LayerSurface, WlrLayer),
}

impl<S: Shell + 'static> Host<S> {
    /// The topmost layer-shell surface on `layers` whose input region is
    /// under the pointer, with the surface hit and where it is.
    fn wlr_under(
        &self,
        layers: &[WlrLayer],
    ) -> Option<(LayerSurface, WlSurface, Point<f64, Logical>)> {
        let map = layer_map_for_output(&self.output);
        let origin = self.displays.main().loc;
        let drawn = |layer: &&WlrLayer| !(self.panels.are_hidden() && **layer == WlrLayer::Top);
        layers.iter().filter(drawn).find_map(|&layer| {
            map.layers_on(layer).rev().find_map(|l| {
                let loc = map.layer_geometry(l)?.loc + origin;
                let (surface, offset) =
                    l.surface_under(self.pointer - loc.to_f64(), WindowSurfaceType::ALL)?;
                Some((l.clone(), surface, (offset + loc).to_f64()))
            })
        })
    }

    /// What layer client, runtime or layer-shell, the pointer is over, in
    /// stacking order.
    fn layer_hit(&self) -> Option<Hit<'_>> {
        let wlr = |layers: &[WlrLayer]| {
            self.wlr_under(layers)
                .map(|(l, _, _)| Hit::Wlr(l.clone(), l.layer()))
        };
        let popup = self.input_method.surface_under(self.pointer);
        popup
            .map(|_| Hit::InputPopup)
            .or_else(|| wlr(&[WlrLayer::Overlay]))
            .or_else(|| self.runtime_under().map(Hit::Runtime))
            .or_else(|| wlr(&[WlrLayer::Top]))
            .or_else(|| wlr(&[WlrLayer::Bottom, WlrLayer::Background]))
    }

    /// Whether pointer input at the pointer goes to a panel, overlay or
    /// layer-shell surface instead of the chrome or windows.
    pub(in crate::host) fn pointer_on_layer(&self) -> bool {
        if self.lock.locked {
            return true;
        }
        let floats = self.chrome.wants_pointer(self.canvas_pos());
        match self.layer_hit() {
            Some(
                Hit::InputPopup
                | Hit::Runtime(Layer {
                    role: Role::Overlay,
                    ..
                })
                | Hit::Wlr(_, WlrLayer::Overlay),
            ) => true,
            // Under what floats over the chrome, as a menu does.
            Some(Hit::Runtime(_) | Hit::Wlr(_, WlrLayer::Top)) => !floats,
            // Under the windows: where neither one nor the chrome is.
            Some(Hit::Wlr(..)) => self.window_under().is_none() && !self.chrome_wants_pointer(),
            None => false,
        }
    }

    /// The surface a press on a layer client gives the keyboard to: a
    /// runtime panel that takes it, or a layer-shell surface that asks for
    /// it.
    pub(in crate::host) fn layer_click_focus(&self) -> Option<WlSurface> {
        if self.lock.locked {
            return self.lock.keyboard(self.pointer);
        }
        match self.layer_hit()? {
            Hit::Runtime(Layer {
                role: Role::Panel { keyboard: true, .. },
                window,
            }) => window.toplevel().map(|t| t.wl_surface().clone()),
            Hit::Runtime(_) => None,
            // Picking a candidate leaves the keyboard on the field.
            Hit::InputPopup => self.panels.focus.clone(),
            Hit::Wlr(layer, _) => layer
                .can_receive_keyboard_focus()
                .then(|| layer.wl_surface().clone()),
        }
    }

    /// The topmost surface under the pointer, of any client, in order.
    pub(in crate::host) fn surface_under(&self) -> Option<(WlSurface, Point<f64, Logical>)> {
        if self.lock.locked {
            return self.lock.surface_under(self.pointer);
        }
        let wlr = |layers: &[WlrLayer]| self.wlr_under(layers).map(|(_, s, at)| (s, at));
        self.input_method
            .surface_under(self.pointer)
            .or_else(|| wlr(&[WlrLayer::Overlay]))
            .or_else(|| self.overlay().and_then(|_| self.window_under()))
            .or_else(|| self.popup_under())
            .or_else(|| wlr(&[WlrLayer::Top]))
            .or_else(|| self.window_under())
            .or_else(|| wlr(&[WlrLayer::Bottom, WlrLayer::Background]))
    }
}
