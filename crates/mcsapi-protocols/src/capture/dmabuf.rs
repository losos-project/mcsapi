//! Captures the GPU draws into a client's dma-buf.

use super::CaptureHandler;
use smithay::{
    backend::{
        allocator::{Buffer as _, Fourcc, Modifier, format::FormatSet},
        renderer::{ImportDma as _, gles::GlesTexture},
    },
    reexports::wayland_server::protocol::wl_buffer::WlBuffer,
    utils::{Logical, Rectangle},
    wayland::dmabuf::get_dmabuf,
};
use tracing::warn;

use super::{Captures, Drawn, Source};
use mcsapi_gl::Current;

/// The dma-buf formats a capture can be drawn into. The frame's alpha
/// means nothing, so only formats without one are offered.
const DMABUF_FORMATS: [Fourcc; 2] = [Fourcc::Xrgb8888, Fourcc::Xbgr8888];

/// Where dma-buf captures go: the device clients allocate them on, and the
/// formats, with their modifiers, the renderer can draw into.
pub(super) struct DmabufTargets {
    pub(super) device: u64,
    pub(super) formats: Vec<(Fourcc, Vec<Modifier>)>,
}

/// What clients are told of dma-buf captures.
#[derive(Default)]
pub(super) enum Offer {
    /// The renderer has not been asked yet.
    #[default]
    Unknown,
    /// It can draw into none.
    Nothing,
    /// It can draw into these.
    Targets(DmabufTargets),
}

/// A dma-buf capture to draw this frame: its request, where in the frame,
/// and the client's buffer as a texture the frame can draw into.
pub struct Blit {
    pub(super) request: usize,
    pub(super) cursor: bool,
    pub(super) rect: Rectangle<i32, Logical>,
    pub(super) texture: GlesTexture,
}

impl Blit {
    /// Copies its part of the frame being drawn into its texture, top row
    /// first as a dma-buf's rows run, where GL's run from the bottom.
    fn draw(&self, gl: &Current<'_>, frame_height: i32) -> bool {
        let r = self.rect;
        let bottom = frame_height - r.loc.y - r.size.h;
        let area = Rectangle::new((r.loc.x, bottom).into(), (r.size.w, r.size.h).into());
        gl.copy_top_first(&self.texture, area)
    }
}

impl Captures {
    /// Draws the frame so far into the dma-buf captures that want it
    /// (`cursor` or not), once the frame has what they show.
    pub fn draw_dmabuf(
        &mut self,
        gl: &Current<'_>,
        blits: &[Blit],
        cursor: bool,
        frame_height: i32,
    ) {
        let mut drew = false;
        for b in blits.iter().filter(|b| b.cursor == cursor) {
            let ok = b.draw(gl, frame_height);
            self.pending[b.request].drawn = if ok { Drawn::Done } else { Drawn::Failed };
            drew |= ok;
        }
        if drew {
            // The client reads its buffer as soon as it is told it is
            // ready, without a fence to wait on.
            gl.finish();
        }
    }

    /// Whether the renderer still has to say where dma-buf captures go.
    #[must_use]
    pub fn dmabuf_unknown(&self) -> bool {
        matches!(self.dmabuf, Offer::Unknown)
    }

    /// What the renderer said: the client device and the formats it can
    /// draw into, of which those in `DMABUF_FORMATS` are offered.
    pub fn set_dmabuf(&mut self, device: Option<u64>, renderable: &FormatSet) {
        let targets = device.and_then(|device| {
            let formats: Vec<(Fourcc, Vec<Modifier>)> = DMABUF_FORMATS
                .into_iter()
                .map(|code| {
                    let modifiers = renderable
                        .iter()
                        .filter(|f| f.code == code)
                        .map(|f| f.modifier)
                        .collect::<Vec<_>>();
                    (code, modifiers)
                })
                .filter(|(_, modifiers)| !modifiers.is_empty())
                .collect();
            (!formats.is_empty()).then_some(DmabufTargets { device, formats })
        });
        self.dmabuf = targets.map_or(Offer::Nothing, Offer::Targets);
    }

    pub(super) fn dmabuf_targets(&self) -> Option<&DmabufTargets> {
        match &self.dmabuf {
            Offer::Targets(targets) => Some(targets),
            Offer::Unknown | Offer::Nothing => None,
        }
    }
}

impl Captures {
    /// The dma-buf captures this frame draws, each client buffer made a
    /// texture before the frame starts; one that cannot be is failed when
    /// the frame is delivered.
    pub fn dmabuf_blits<D: CaptureHandler>(host: &mut D) -> Vec<Blit> {
        let waiting: Vec<_> = host
            .captures()
            .pending
            .iter()
            .enumerate()
            .filter(|(_, r)| get_dmabuf(&r.buffer).is_ok())
            .map(|(i, r)| (i, r.cursor, r.region, r.source.clone()))
            .collect();
        let wanted: Vec<(usize, bool, Rectangle<i32, Logical>)> = waiting
            .into_iter()
            .filter(|(.., source)| !matches!(source, Source::Window(id) if host.has_window(*id)))
            .filter_map(|(i, cursor, region, source)| {
                let rect = source.rect(host)?;
                Some((i, cursor, region.unwrap_or(rect)))
            })
            .collect();
        let mut blits = Vec::with_capacity(wanted.len());
        for (request, cursor, rect) in wanted {
            let (renderer, captures) = host.capture_renderer();
            let pending = &mut captures.pending[request];
            let Ok(dmabuf) = get_dmabuf(&pending.buffer).cloned() else {
                continue;
            };
            match renderer.import_dmabuf(&dmabuf, None) {
                Ok(texture) => blits.push(Blit {
                    request,
                    cursor,
                    rect,
                    texture,
                }),
                Err(e) => {
                    warn!(error = %e, "cannot draw a capture into its dma-buf");
                    pending.drawn = Drawn::Failed;
                }
            }
        }
        blits
    }
}

/// Whether `buffer` is a dma-buf of `size` in a format captures draw into.
pub(super) fn dmabuf_fits(buffer: &WlBuffer, (w, h): (i32, i32)) -> Option<bool> {
    let dmabuf = get_dmabuf(buffer).ok()?;
    let size = dmabuf.size();
    Some(size.w == w && size.h == h && DMABUF_FORMATS.contains(&dmabuf.format().code))
}
