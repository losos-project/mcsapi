//! What a frame draws of the layer surfaces, and telling them it was shown.

use std::time::Duration;

use smithay::{
    backend::renderer::{
        element::{AsRenderElements, surface::WaylandSurfaceRenderElement},
        gles::GlesRenderer,
    },
    desktop::layer_map_for_output,
    output::Output,
    utils::Scale,
    wayland::shell::wlr_layer::Layer as WlrLayer,
};

use super::super::Host;
use mcsapi_protocols::effects::surface_blurs;
use mcsapi_shell::{Blur, Shell};

impl<S: Shell + 'static> Host<S> {
    pub(in crate::host) fn wlr_send_frames(&self, now: Duration) {
        for layer in layer_map_for_output(&self.output).layers() {
            layer.send_frame(&self.output, now, Some(Duration::ZERO), |_, _| {
                Some(self.output.clone())
            });
        }
    }
}

/// The layer-shell surfaces on `layer`, bottom to top: what to blur
/// behind each (`effects`), and its render elements (front to back, as
/// `draw_surfaces` takes them).
pub(in crate::host) fn wlr_elements(
    output: &Output,
    renderer: &mut GlesRenderer,
    layer: WlrLayer,
) -> Vec<(Vec<Blur>, Vec<WaylandSurfaceRenderElement<GlesRenderer>>)> {
    let scale = Scale::from(1.0);
    let origin = output.current_location();
    let map = layer_map_for_output(output);
    map.layers_on(layer)
        .filter_map(|l| {
            let mut geometry = map.layer_geometry(l)?;
            geometry.loc += origin;
            let blurs = surface_blurs(l.wl_surface(), geometry.loc, geometry);
            let elements = l.render_elements(renderer, geometry.loc.to_physical(1), scale, 1.0);
            Some((blurs, elements))
        })
        .collect()
}
