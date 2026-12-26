//! The clients' GPU, where the processor draws the frame: it copies what
//! they drew on it to memory, which is where the processor can draw from.

use std::path::Path;

use smithay::{
    backend::{
        allocator::{Buffer as _, Fourcc, dmabuf::Dmabuf, format::FormatSet, gbm::GbmDevice},
        drm::{DrmNode, NodeType},
        egl::{EGLContext, EGLDisplay},
        renderer::{
            Bind as _, ExportMem as _, Frame, ImportDma as _, Offscreen as _, Renderer as _,
            Texture as _,
            gles::{GlesRenderer, GlesTexture},
        },
    },
    reexports::rustix::fs::{Mode, OFlags, open},
    utils::{Buffer as BufferCoord, DeviceFd, Physical, Rectangle, Size, Transform},
};
use tracing::info;

use super::{Result, mesa::renderer_name};

mod late;

pub use late::Late;

/// The GPU clients draw on, through its render node, which gives neither its
/// displays nor what others draw.
///
/// The processor could map a client's buffer itself, but only one laid out
/// in rows, and it reads a graphics card's own memory at a small part of the
/// speed the card writes the main memory at. On a virtual machine's card
/// what it would read is not even what was drawn. So the GPU copies, once
/// for each frame of a client, and is idle otherwise.
#[derive(Debug)]
pub struct Copier {
    renderer: GlesRenderer,
    /// Where a buffer is drawn to be read back, at least as large as the
    /// last one. Any buffer the GPU can draw from can be copied this way,
    /// video and ten-bit colours too, while few can be read as they are.
    canvas: Option<GlesTexture>,
    /// What the next frame copies.
    pub late: Late,
}

impl Copier {
    /// Opens the GPU of `node`.
    ///
    /// Fails where there is none that draws: a firmware's framebuffer has no
    /// render node, and a virtual machine's card without 3D has one that
    /// Mesa then draws for on the processor.
    pub(crate) fn open(node: DrmNode) -> Result<Self> {
        let path = node
            .dev_path_with_type(NodeType::Render)
            .ok_or("the card has no render node")?;
        let mut renderer = Self::renderer(&path)?;
        let name = renderer_name(&mut renderer);
        if mcsapi_scene::rasterizer::is_software(&name) {
            return Err(format!("{} draws on the processor ({name})", path.display()).into());
        }
        if renderer.dmabuf_formats().iter().next().is_none() {
            return Err(format!("{name} shares no buffers").into());
        }
        info!(gpu = %name, "clients may draw on the GPU");
        Ok(Self {
            renderer,
            canvas: None,
            late: Late::default(),
        })
    }

    fn renderer(path: &Path) -> Result<GlesRenderer> {
        let fd = open(path, OFlags::RDWR | OFlags::CLOEXEC, Mode::empty())
            .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
        let gbm = GbmDevice::new(DeviceFd::from(fd))?;
        // SAFETY: the display keeps the GBM device it is made of.
        let egl = unsafe { EGLDisplay::new(gbm)? };
        let context = EGLContext::new(&egl)?;
        // SAFETY: the context is new and used by nothing else.
        Ok(unsafe { GlesRenderer::new(context)? })
    }

    /// The buffers it can copy.
    pub(crate) fn formats(&self) -> FormatSet {
        self.renderer.dmabuf_formats()
    }

    /// Whether `buffer`, which a client just made, can be copied.
    pub(crate) fn check(&mut self, buffer: &Dmabuf) -> Result {
        Ok(self.renderer.import_dmabuf(buffer, None).map(drop)?)
    }

    /// Hands `take` the pixels of `area` in `buffer`, top row first and
    /// without gaps, as red, green, blue and alpha bytes
    /// ([`Fourcc::Abgr8888`]).
    /// # Errors
    /// When the GPU cannot import the buffer, draw it or read it back.
    pub fn copy<T>(
        &mut self,
        buffer: &Dmabuf,
        area: Rectangle<i32, BufferCoord>,
        take: impl FnOnce(&[u8]) -> T,
    ) -> Result<T> {
        let size = buffer.size();
        let texture = self.renderer.import_dmabuf(buffer, None)?;
        let mut canvas = match self.canvas.take() {
            Some(canvas)
                if canvas.width() >= buffer.width() && canvas.height() >= buffer.height() =>
            {
                canvas
            }
            _ => self.renderer.create_buffer(Fourcc::Abgr8888, size)?,
        };
        let copied = {
            let mut target = self.renderer.bind(&mut canvas)?;
            let shown = Size::<i32, Physical>::from((size.w, size.h));
            let part = Rectangle::new(
                (area.loc.x, area.loc.y).into(),
                (area.size.w, area.size.h).into(),
            );
            let whole = Rectangle::from_size(shown);
            let mut frame = self
                .renderer
                .render(&mut target, shown, Transform::Normal)?;
            // Called opaque, so that it replaces what the canvas held.
            Frame::render_texture_from_to(
                &mut frame,
                &texture,
                Rectangle::from_size(size).to_f64(),
                whole,
                &[part],
                &[whole],
                Transform::Normal,
                1.0,
            )?;
            // Read by the same context, which draws before it reads.
            let _sync = frame.finish()?;
            self.renderer
                .copy_framebuffer(&target, area, Fourcc::Abgr8888)?
        };
        self.canvas = Some(canvas);
        let taken = take(self.renderer.map_texture(&copied)?);
        drop(copied);
        // Smithay frees the copy, and what it kept of buffers whose client
        // is done with them, only when told to or at the next frame.
        self.renderer.cleanup_texture_cache()?;
        Ok(taken)
    }
}
