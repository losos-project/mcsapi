//! The clients' surfaces a frame is drawn from.

use smithay::{
    backend::renderer::{
        element::{AsRenderElements, Element, surface::WaylandSurfaceRenderElement},
        gles::GlesRenderer,
    },
    utils::{Physical, Rectangle, Scale},
    wayland::shell::wlr_layer::Layer as WlrLayer,
};

use super::{
    Host,
    bounds::{Bounds, WindowElement},
    layer_shell,
    painted::Painted,
};
use mcsapi_protocols::effects::surface_blurs;
use mcsapi_shell::{Blur, Placement, Role, Shell};

#[cfg(feature = "kms")]
use mcsapi_scene::held::Held;

/// One client's surfaces, front to back.
type Surfaces = Vec<WaylandSurfaceRenderElement<GlesRenderer>>;

/// Every surface of a frame, by the layer it is in. Pairs hold what the
/// client asked to blur behind its surfaces first.
pub(super) struct ClientElements {
    /// The shell's windows, one entry per placement.
    pub(super) windows: Vec<(Vec<Blur>, Vec<WindowElement>)>,
    /// Runtime panels, which go under the chrome, so its popups can overlap
    /// them.
    pub(super) panels: Vec<Surfaces>,
    /// Runtime overlays, which go above it.
    pub(super) overlays: Vec<Surfaces>,
    pub(super) wlr_below: Vec<(Vec<Blur>, Surfaces)>,
    pub(super) wlr_top: Vec<(Vec<Blur>, Surfaces)>,
    pub(super) wlr_overlay: Vec<(Vec<Blur>, Surfaces)>,
    pub(super) lock: Surfaces,
    pub(super) input_popups: Surfaces,
}

impl ClientElements {
    /// Every element, whichever layer it is in.
    pub(super) fn all(&self) -> impl Iterator<Item = &dyn Element> {
        [&self.wlr_below, &self.wlr_top, &self.wlr_overlay]
            .into_iter()
            .flatten()
            .map(|(_, elements)| elements)
            .chain(&self.panels)
            .chain(&self.overlays)
            .chain([&self.lock, &self.input_popups])
            .flatten()
            .map(|e| e as &dyn Element)
            .chain(self.windows.iter().flat_map(|(_, e)| e).map(|e| e as _))
    }

    /// Every blur a client asked for.
    pub(super) fn blurs(&self) -> impl Iterator<Item = &Blur> {
        self.windows.iter().flat_map(|(behind, _)| behind).chain(
            [&self.wlr_below, &self.wlr_top, &self.wlr_overlay]
                .into_iter()
                .flatten()
                .flat_map(|(behind, _)| behind),
        )
    }

    /// Cuts out of the wallpaper and the decorations what an opaque window
    /// over them hides, its own decoration included. Under two tiled windows
    /// both were filled in full every frame and almost none of it seen; on a
    /// GPU at its lowest clock the wallpaper was the frame's costliest layer.
    pub(super) fn hide_covered(&self, painted: &mut Painted, full: Rectangle<i32, Physical>) {
        // From the top down, what no window so far covers.
        let mut open = vec![full];
        for (i, (_, elements)) in self.windows.iter().enumerate().rev() {
            // A moving window is drawn elsewhere, so it covers nothing.
            if painted.placements[i].motion.is_none() {
                open = Rectangle::subtract_rects_many(open, Self::opaque(elements));
                painted.decorations[i].keep(&open);
            }
        }
        if open != [full] {
            painted.background.keep(&open);
        }
    }

    /// Where a window says that it is opaque.
    fn opaque(elements: &[impl Element]) -> impl Iterator<Item = Rectangle<i32, Physical>> {
        let scale = Scale::from(1.0);
        elements.iter().flat_map(move |element| {
            let at = element.geometry(scale).loc;
            let regions = element.opaque_regions(scale);
            let regions: Vec<_> = regions.iter().copied().collect();
            regions
                .into_iter()
                .map(move |r| Rectangle::new(r.loc + at, r.size))
        })
    }

    /// Hands every buffer drawn, and the cursor's, to `held`.
    #[cfg(feature = "kms")]
    pub(super) fn hold(self, held: &mut Held, cursor: Surfaces) {
        let layers = self
            .wlr_below
            .into_iter()
            .chain(self.wlr_top)
            .chain(self.wlr_overlay);
        held.hold(self.windows.into_iter().flat_map(|(_, elements)| elements));
        held.hold(
            layers
                .map(|(_, elements)| elements)
                .chain(self.panels)
                .chain(self.overlays)
                .chain([self.lock, self.input_popups, cursor])
                .flatten(),
        );
    }
}

impl<S: Shell> Host<S> {
    /// Imports the clients' buffers for a frame, before it starts.
    pub(super) fn gather_elements(&mut self, placements: &[Placement]) -> ClientElements {
        let scale = Scale::from(1.0);
        let screen = self.screen();
        let renderer = self.backend.renderer();
        let mut windows = Vec::new();
        for p in placements {
            let elements = self
                .windows
                .get(&p.window)
                .and_then(|w| Some((w, self.space.element_location(w)?)))
                .map_or_default(|(w, loc)| {
                    let blurs = w
                        .toplevel()
                        .map_or_default(|t| surface_blurs(t.wl_surface(), loc, p.client));
                    let alpha = p.motion.map_or(1.0, |m| f32::from(m.opacity) / 255.0);
                    let elements = Bounds(p.client).elements(w, renderer, loc, screen, alpha);
                    (blurs, elements)
                });
            windows.push(elements);
        }
        let mut panels = Vec::new();
        let mut overlays = Vec::new();
        for layer in &self.panels.layers {
            let Some(loc) = self.space.element_location(&layer.window) else {
                continue;
            };
            let elements = layer
                .window
                .render_elements::<WaylandSurfaceRenderElement<_>>(
                    renderer,
                    loc.to_physical_precise_round(scale),
                    scale,
                    1.0,
                );
            match layer.role {
                Role::Overlay => overlays.push(elements),
                _ => panels.push(elements),
            }
        }

        let wlr_below: Vec<_> = [WlrLayer::Background, WlrLayer::Bottom]
            .into_iter()
            .flat_map(|layer| layer_shell::wlr_elements(&self.output, renderer, layer))
            .collect();
        ClientElements {
            windows,
            panels,
            overlays,
            wlr_below,
            wlr_top: if self.panels.are_hidden() {
                Vec::new()
            } else {
                layer_shell::wlr_elements(&self.output, renderer, WlrLayer::Top)
            },
            wlr_overlay: layer_shell::wlr_elements(&self.output, renderer, WlrLayer::Overlay),
            lock: self.lock.elements(renderer),
            input_popups: self.input_method.elements(renderer, scale),
        }
    }
}
