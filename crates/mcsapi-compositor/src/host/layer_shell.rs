//! `zwlr_layer_shell_v1`: bars, docks, wallpapers, notifications and
//! launchers from other projects (waybar, swaybg, mako, fuzzel) anchored to
//! the output's edges. Smithay's layer map places them and works out the
//! area their exclusive zones leave; that area reaches the shell through
//! `Shell::set_reserved`, together with what runtime panels cover.
//!
//! Stacking, bottom to top: the shell's wallpaper, the background and
//! bottom layers, windows, the top layer with runtime panels, the chrome,
//! runtime overlays, the overlay layer. Pointer input follows the same
//! order, except that the top layer, like runtime panels, gives way to the
//! chrome while one of its popups is open, and the bottom and background
//! layers get only what neither a window nor the shell wants.
//!
//! The keyboard goes to the topmost surface on the top or overlay layer that
//! asks for it exclusively; one that takes it on demand gets it when
//! clicked, as a runtime panel that takes the keyboard does. The shell's
//! shortcuts still come first for both.
//!
//! An input method's popup (see `input_method`) is above all of them.
//! While the session is locked (see `lock`) all of this gives way to the
//! locker's surface.

use smithay::{
    delegate_layer_shell,
    desktop::{LayerSurface, WindowSurfaceType, layer_map_for_output},
    reexports::wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    wayland::{
        compositor::with_states,
        shell::{
            wlr_layer::{
                self, KeyboardInteractivity, Layer as WlrLayer, LayerSurfaceCachedState,
                LayerSurfaceData, WlrLayerShellHandler, WlrLayerShellState,
            },
            xdg::PopupSurface,
        },
    },
};
use tracing::warn;

use super::{Host, Route, security::unsandboxed};
use mcsapi_shell::{Reserved, Shell};

mod draw;
mod hit;

pub(super) use draw::wlr_elements;

pub(super) struct LayerShell {
    state: WlrLayerShellState,
}

impl LayerShell {
    pub(super) fn new<S: Shell + 'static>(dh: &DisplayHandle) -> Self {
        Self {
            state: WlrLayerShellState::new_with_filter::<Host<S>, _>(dh, unsandboxed),
        }
    }
}

impl<S: Shell + 'static> Host<S> {
    /// The layer-shell surface holding the keyboard exclusively: the
    /// topmost on the overlay or top layer that asks to.
    pub(super) fn wlr_exclusive_keyboard(&self) -> Option<WlSurface> {
        let map = layer_map_for_output(&self.output);
        [WlrLayer::Overlay, WlrLayer::Top]
            .into_iter()
            .find_map(|layer| {
                map.layers_on(layer).rev().find(|l| {
                    with_states(l.wl_surface(), |states| {
                        states
                            .cached_state
                            .get::<LayerSurfaceCachedState>()
                            .current()
                            .keyboard_interactivity
                            == KeyboardInteractivity::Exclusive
                    })
                })
            })
            .map(|l| l.wl_surface().clone())
    }

    /// Re-places layer-shell surfaces for the output's size, and returns
    /// what their exclusive zones cover.
    pub(super) fn arrange_wlr_layers(&self) -> Reserved {
        let size = self.displays.main().size;
        let mut map = layer_map_for_output(&self.output);
        map.arrange();
        let zone = map.non_exclusive_zone();
        Reserved {
            top: zone.loc.y,
            left: zone.loc.x,
            bottom: size.h - zone.loc.y - zone.size.h,
            right: size.w - zone.loc.x - zone.size.w,
        }
    }

    /// Sends a layer surface its first configure, sized by where the map
    /// puts it, after the commit that set its anchors and size (or after it
    /// unmapped itself with a null buffer and commits again).
    pub(super) fn wlr_commit(&mut self, surface: &WlSurface) {
        let mut map = layer_map_for_output(&self.output);
        if map
            .layer_for_surface(surface, WindowSurfaceType::TOPLEVEL)
            .is_none()
        {
            return;
        }
        let configured = with_states(surface, |states| {
            states
                .data_map
                .get::<LayerSurfaceData>()
                .and_then(|d| d.lock().ok().map(|d| d.initial_configure_sent))
                .unwrap_or(true)
        });
        map.arrange();
        if !configured
            && let Some(layer) = map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL)
        {
            layer.layer_surface().send_configure();
        }
        drop(map);
        // Its exclusive zone or keyboard interactivity may have changed.
        self.sync();
    }
}

impl<S: Shell + 'static> WlrLayerShellHandler for Host<S> {
    fn shell_state(&mut self) -> &mut WlrLayerShellState {
        &mut self.layer_shell.state
    }

    /// There is one output, so a surface goes there whichever it asked for.
    fn new_layer_surface(
        &mut self,
        surface: wlr_layer::LayerSurface,
        _output: Option<smithay::reexports::wayland_server::protocol::wl_output::WlOutput>,
        _layer: WlrLayer,
        namespace: String,
    ) {
        let layer = LayerSurface::new(surface, namespace);
        if let Err(e) = layer_map_for_output(&self.output).map_layer(&layer) {
            warn!(error = %e, "cannot map layer surface");
        }
    }

    fn new_popup(&mut self, _parent: wlr_layer::LayerSurface, _popup: PopupSurface) {
        // Tracked by the xdg-shell handler like every popup; the layer map
        // finds it through its parent.
    }

    fn layer_destroyed(&mut self, surface: wlr_layer::LayerSurface) {
        let mut map = layer_map_for_output(&self.output);
        let layer = map
            .layers()
            .find(|l| l.layer_surface() == &surface)
            .cloned();
        if let Some(layer) = layer {
            map.unmap_layer(&layer);
        }
        drop(map);
        if self.panels.focus.as_ref() == Some(surface.wl_surface()) {
            self.panels.focus = None;
        }
        if self.routing.route == Some(Route::Layer) {
            self.routing.route = None;
        }
        self.sync();
    }
}

delegate_layer_shell!(@<S: Shell + 'static> Host<S>);
