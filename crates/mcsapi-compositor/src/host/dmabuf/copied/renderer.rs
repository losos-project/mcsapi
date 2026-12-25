//! What Smithay asks of a renderer it imports a surface into.

use smithay::{
    backend::renderer::{
        ContextId, DebugFlags, ImportAll, Renderer, RendererSuper, TextureFilter,
        gles::{GlesError, GlesFrame, GlesTarget, GlesTexture},
        sync::SyncPoint,
    },
    reexports::wayland_server::protocol::wl_buffer::WlBuffer,
    utils::{Buffer as BufferCoord, Physical, Rectangle, Size, Transform},
    wayland::{compositor::SurfaceData, dmabuf::get_dmabuf},
};

use super::Copying;

impl RendererSuper for Copying<'_> {
    type Error = GlesError;
    type TextureId = GlesTexture;
    type Framebuffer<'buffer> = GlesTarget<'buffer>;
    type Frame<'frame, 'buffer>
        = GlesFrame<'frame, 'buffer>
    where
        'buffer: 'frame,
        Self: 'frame;
}

/// The frame's renderer in everything but where a buffer comes from.
impl Renderer for Copying<'_> {
    fn context_id(&self) -> ContextId<GlesTexture> {
        self.renderer.context_id()
    }

    fn downscale_filter(&mut self, filter: TextureFilter) -> Result<(), GlesError> {
        self.renderer.downscale_filter(filter)
    }

    fn upscale_filter(&mut self, filter: TextureFilter) -> Result<(), GlesError> {
        self.renderer.upscale_filter(filter)
    }

    fn set_debug_flags(&mut self, flags: DebugFlags) {
        self.renderer.set_debug_flags(flags);
    }

    fn debug_flags(&self) -> DebugFlags {
        self.renderer.debug_flags()
    }

    fn render<'frame, 'buffer>(
        &'frame mut self,
        framebuffer: &'frame mut GlesTarget<'buffer>,
        size: Size<i32, Physical>,
        transform: Transform,
    ) -> Result<GlesFrame<'frame, 'buffer>, GlesError>
    where
        'buffer: 'frame,
    {
        self.renderer.render(framebuffer, size, transform)
    }

    fn wait(&mut self, sync: &SyncPoint) -> Result<(), GlesError> {
        self.renderer.wait(sync)
    }
}

impl ImportAll for Copying<'_> {
    fn import_buffer(
        &mut self,
        buffer: &WlBuffer,
        surface: Option<&SurfaceData>,
        damage: &[Rectangle<i32, BufferCoord>],
    ) -> Option<Result<GlesTexture, GlesError>> {
        let buffer = get_dmabuf(buffer).ok()?;
        Some(self.import(buffer, surface?, damage))
    }
}
