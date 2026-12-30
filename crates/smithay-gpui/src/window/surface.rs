//! The offscreen renderer behind a window.

use gpui::{DevicePixels, PlatformAtlas, PlatformHeadlessRenderer, Scene, Size};
use gpui_wgpu::WgpuHeadlessRenderer;
use std::sync::Arc;

use crate::Frame;

/// GPUI's wgpu renderer drawing into a texture it reads back, which is what a
/// compositor needs from a window it cannot give a native surface.
pub(crate) struct Surface {
    renderer: WgpuHeadlessRenderer,
}

impl Surface {
    pub(crate) fn new() -> anyhow::Result<Self> {
        Ok(Self {
            renderer: WgpuHeadlessRenderer::new()?,
        })
    }

    /// Loads the driver every surface draws with from then on.
    pub(crate) fn load() -> anyhow::Result<()> {
        WgpuHeadlessRenderer::new().map(drop)
    }

    pub(crate) fn atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.renderer.sprite_atlas()
    }

    /// Draws `scene` at `size` device pixels and reads the picture back.
    pub(crate) fn draw(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
        scale: f32,
    ) -> anyhow::Result<Frame> {
        let image = self.renderer.render_scene_to_image(scene, size)?;
        Ok(Frame {
            width: image.width(),
            height: image.height(),
            scale,
            rgba: image.into_raw(),
        })
    }
}
