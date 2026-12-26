//! Keeps a window to the rectangle the shell gave it. A client picks the
//! size of its buffers and where its subsurfaces are, so without this an app
//! could draw over another window or the shell, and take the clicks meant for
//! them. Popups may leave their window, since menus do; the screen cuts them.
//!
//! The rectangle is [`mcsapi_shell::Placement::client`], not the frame, so a client
//! cannot draw over its own title bar either. A shadow a client draws around
//! itself, outside its window geometry, is cut too.

use mcsapi::Geometry;
use smithay::{
    backend::renderer::{
        element::{
            Element, Kind,
            surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
            utils::CropRenderElement,
        },
        gles::GlesRenderer,
        utils::RendererSurfaceStateUserData,
    },
    desktop::{PopupManager, Window, WindowSurfaceType},
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    utils::{Logical, Point, Rectangle, Scale},
    wayland::{
        compositor::{get_parent, with_states},
        seat::WaylandFocus,
    },
};

use super::Host;
use mcsapi_shell::{Placement, Shell};

#[cfg(test)]
mod tests;

/// One surface of a window, cut to where it may be drawn.
pub(super) type WindowElement = CropRenderElement<WaylandSurfaceRenderElement<GlesRenderer>>;

/// Where on the screen a client may draw and take input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Bounds(pub(super) Geometry);

impl Bounds {
    /// Whether `point` is on one of its pixels.
    pub(super) fn contains(self, point: Point<f64, Logical>) -> bool {
        self.0.to_f64().contains(point)
    }

    /// The point on its pixels closest to `point`; `None` when it is empty.
    pub(super) fn nearest(self, point: Point<f64, Logical>) -> Option<Point<f64, Logical>> {
        (!self.0.is_empty()).then(|| {
            let last = (self.0.size.w - 1, self.0.size.h - 1);
            point.constrain(Rectangle::new(self.0.loc, last.into()).to_f64())
        })
    }

    /// `element` without what lies outside; `None` when nothing is left.
    fn crop<E: Element>(self, element: E) -> Option<CropRenderElement<E>> {
        CropRenderElement::from_element(element, 1.0, self.0.to_physical(1))
    }

    /// What `window`, whose origin is at `at`, shows, topmost first: its
    /// popups cut to `screen`, then its own surfaces cut to these bounds.
    pub(super) fn elements(
        self,
        window: &Window,
        renderer: &mut GlesRenderer,
        at: Point<i32, Logical>,
        screen: Self,
        alpha: f32,
    ) -> Vec<WindowElement> {
        let Some(surface) = window.wl_surface() else {
            return Vec::new();
        };
        let origin = at + window.geometry().loc;
        let mut elements = Vec::new();
        let mut draw = |surface: &WlSurface, at: Point<i32, Logical>, bounds: Self| {
            let tree: Vec<WaylandSurfaceRenderElement<GlesRenderer>> =
                render_elements_from_surface_tree(
                    renderer,
                    surface,
                    at.to_physical(1),
                    Scale::from(1.0),
                    alpha,
                    Kind::Unspecified,
                );
            elements.extend(tree.into_iter().filter_map(|e| bounds.crop(e)));
        };
        for (popup, offset) in PopupManager::popups_for_surface(&surface) {
            let at = origin + offset - popup.geometry().loc;
            draw(popup.wl_surface(), at, screen);
        }
        draw(&surface, at, self);
        elements
    }

    /// The surface of `window`, whose origin is at `at`, that `point` is on,
    /// and where that surface is: a popup anywhere, any other only in bounds.
    pub(super) fn surface_under(
        self,
        window: &Window,
        at: Point<i32, Logical>,
        point: Point<f64, Logical>,
    ) -> Option<(WlSurface, Point<f64, Logical>)> {
        let find = |kind| window.surface_under(point - at.to_f64(), kind);
        find(WindowSurfaceType::POPUP | WindowSurfaceType::SUBSURFACE)
            .or_else(|| {
                self.contains(point)
                    .then(|| find(WindowSurfaceType::TOPLEVEL | WindowSurfaceType::SUBSURFACE))?
            })
            .map(|(surface, offset)| (surface, (offset + at).to_f64()))
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Bounds for what may be anywhere on the screen.
    pub(super) fn screen(&self) -> Bounds {
        let size = self.backend.size();
        Bounds(Geometry::from_size((size.w, size.h).into()))
    }

    /// Where `window` may draw: runtime clients are the session's own and may
    /// draw anywhere, any other window only where the shell placed it.
    fn bounds_of(&self, window: &Window, placements: &[Placement]) -> Option<Bounds> {
        if self.panels.layers.iter().any(|l| l.window == *window) {
            return Some(self.screen());
        }
        placements
            .iter()
            .find(|p| self.windows.get(&p.window) == Some(window))
            .map(|p| Bounds(p.client))
    }

    /// The topmost surface of a window under the pointer, and where it is.
    pub(super) fn window_under(&self) -> Option<(WlSurface, Point<f64, Logical>)> {
        let placements = self.shell.placements();
        self.space.elements().rev().find_map(|window| {
            let at = self.space.element_location(window)?;
            self.bounds_of(window, &placements)?
                .surface_under(window, at, self.pointer)
        })
    }

    /// The part of `surface`, whose origin is at `origin`, that its window
    /// shows, or of a popup or layer that the screen does.
    pub(super) fn shown_part(
        &self,
        surface: &WlSurface,
        origin: Point<f64, Logical>,
    ) -> Option<Bounds> {
        let size = with_states(surface, |states| {
            let data = states.data_map.get::<RendererSurfaceStateUserData>()?;
            data.lock().ok()?.surface_size()
        })?;
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        let bounds = match self.wayland_window_of(&root) {
            Some((_, window)) => self.bounds_of(window, &self.shell.placements())?,
            None => self.screen(),
        };
        Rectangle::new(origin.to_i32_round(), size)
            .intersection(bounds.0)
            .map(Bounds)
    }

    /// Moves the pointer to `to` for the client of `surface`, unless another
    /// client or the shell is there. Says whether it moved.
    pub(super) fn place_pointer(&mut self, surface: &WlSurface, to: Point<f64, Logical>) -> bool {
        let from = std::mem::replace(&mut self.pointer, to);
        let own = (self.pointer_on_layer() || !self.chrome_wants_pointer())
            && self
                .surface_under()
                .is_some_and(|(under, _)| under.id().same_client_as(&surface.id()));
        if !own {
            self.pointer = from;
        }
        own
    }
}
