//! Runtime panels and overlays, which the compositor places itself.

use mcsapi::Geometry;
use smithay::{
    desktop::Window,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::State as ToplevelState,
        wayland_server::protocol::wl_surface::WlSurface,
    },
};

use super::{Host, launch::RuntimeChild};
use mcsapi_shell::{Reserved, Role, Shell};

/// A toplevel from a runtime client with a panel or overlay role, placed by
/// the compositor instead of the shell.
pub(super) struct Layer {
    pub(super) window: Window,
    pub(super) role: Role,
}

/// The runtime clients this compositor started, and what they show.
#[derive(Default)]
pub(super) struct Panels {
    pub(super) runtime: Vec<RuntimeChild>,
    /// Their mapped panels and overlays, bottom to top.
    pub(super) layers: Vec<Layer>,
    /// The panel a click gave the keyboard to ([`Role::Panel`] `keyboard`).
    pub(super) focus: Option<WlSurface>,
    /// Whether a fullscreen window hides the panels.
    hidden: bool,
    /// What the shell was last told panels cover.
    pub(super) reserved: Reserved,
}

impl Panels {
    /// Whether a fullscreen window hides them.
    pub(super) const fn are_hidden(&self) -> bool {
        self.hidden
    }

    /// Hides them, or shows them again. One that is hidden gives the
    /// keyboard back.
    pub(super) fn hide(&mut self, hidden: bool) {
        if hidden && !self.hidden {
            self.focus = None;
        }
        self.hidden = hidden;
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Where a runtime client is: on the main display.
    fn panel_geometry(&self, role: Role) -> Option<Geometry> {
        let area = self.displays.main();
        let g = role.geometry((area.size.w, area.size.h))?;
        Some(Geometry::new(g.loc + area.loc, g.size))
    }

    /// Places panels and overlays on the displays and tells the shell what
    /// panels cover.
    pub(super) fn arrange_layers(&mut self) {
        for layer in &self.panels.layers {
            let Some(g) = self.panel_geometry(layer.role) else {
                continue;
            };
            if let Some(toplevel) = layer.window.toplevel() {
                toplevel.with_pending_state(|state| {
                    state.size = Some(g.size);
                    state.states.set(ToplevelState::Activated);
                });
                if toplevel.is_initial_configure_sent() {
                    toplevel.send_pending_configure();
                }
            }
            if self.panels.hidden && layer.role != Role::Overlay {
                self.space.unmap_elem(&layer.window);
                continue;
            }
            let offset = layer.window.geometry().loc;
            self.space
                .map_element(layer.window.clone(), g.loc - offset, false);
            self.space.raise_element(&layer.window, false);
        }
        // Runtime panels and layer-shell surfaces both start from the
        // output's edges, so the larger of the two covers each edge.
        let panels = Reserved::of(self.panels.layers.iter().map(|l| l.role));
        let wlr = self.arrange_wlr_layers();
        self.arrange_lock();
        let reserved = Reserved {
            top: panels.top.max(wlr.top),
            bottom: panels.bottom.max(wlr.bottom),
            left: panels.left.max(wlr.left),
            right: panels.right.max(wlr.right),
        };
        if reserved != self.panels.reserved {
            self.panels.reserved = reserved;
            self.shell.set_reserved(reserved);
        }
    }

    /// The topmost panel or overlay under the pointer; an overlay takes all,
    /// on the other displays too.
    pub(super) fn layer_under(&self) -> Option<&Layer> {
        let (x, y) = self.point();
        self.panels.layers.iter().rev().find(|layer| {
            layer.role == Role::Overlay
                || (!self.panels.hidden
                    && self
                        .panel_geometry(layer.role)
                        .is_some_and(|g| g.contains((x, y))))
        })
    }

    /// The overlay that has the keyboard, if one is mapped.
    pub(super) fn overlay(&self) -> Option<&Layer> {
        self.panels
            .layers
            .iter()
            .rev()
            .find(|l| l.role == Role::Overlay)
    }
}
