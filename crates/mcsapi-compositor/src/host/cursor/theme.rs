//! Named shapes, loaded from the XCursor theme and shown frame by frame.

use std::time::Duration;

use mcsapi_nearest::Nearest;
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            ImportMem,
            gles::{GlesRenderer, GlesTexture},
        },
    },
    input::pointer::CursorIcon,
    utils::{Logical, Point, Size, Transform},
};
use tracing::warn;

use super::Cursors;

/// A frame ready to draw: its texture, hotspot, size, and which frame of
/// its animation it is.
pub(super) type Frame = (GlesTexture, Point<i32, Logical>, Size<i32, Logical>, usize);

/// One frame of a themed cursor.
pub(super) struct Image {
    pub(super) size: Size<i32, Logical>,
    pub(super) hotspot: Point<i32, Logical>,
    delay: Duration,
    rgba: Vec<u8>,
    pub(super) texture: Option<GlesTexture>,
}

impl Cursors {
    /// Loads `icon` from the theme, under its CSS name or an older X11
    /// alias.
    pub(super) fn load(&mut self, icon: CursorIcon) -> Option<&mut Vec<Image>> {
        let size = self.size;
        let theme = &self.theme;
        self.images
            .entry(icon)
            .or_insert_with(|| {
                let path = std::iter::once(icon.name())
                    .chain(icon.alt_names().iter().copied())
                    .find_map(|name| theme.load_icon(name))?;
                let bytes = std::fs::read(&path)
                    .map_err(|e| warn!(?path, error = %e, "cannot read cursor"))
                    .ok()?;
                let images = xcursor::parser::parse_xcursor(&bytes)?;
                // The nominal size closest to the one asked for, with every
                // frame of its animation.
                let nominal = images
                    .iter()
                    .map(|i| i.size)
                    .min_by_key(|&s| s.abs_diff(size))?;
                let frames: Vec<Image> = images
                    .into_iter()
                    .filter(|i| i.size == nominal)
                    .map(|i| {
                        let [w, h, x, y] =
                            [i.width, i.height, i.xhot, i.yhot].map(Nearest::<i32>::nearest);
                        Image {
                            size: (w, h).into(),
                            hotspot: (x, y).into(),
                            delay: Duration::from_millis(u64::from(i.delay)),
                            rgba: i.pixels_rgba,
                            texture: None,
                        }
                    })
                    .collect();
                (!frames.is_empty()).then_some(frames)
            })
            .as_mut()
    }

    /// The themed frame of `icon` to show at `elapsed`, as a texture.
    pub(super) fn image(
        &mut self,
        renderer: &mut GlesRenderer,
        icon: CursorIcon,
        elapsed: Duration,
    ) -> Option<Frame> {
        let frames = match self.load(icon) {
            Some(frames) => frames,
            None if icon != CursorIcon::Default => self.load(CursorIcon::Default)?,
            None => return None,
        };
        let total: Duration = frames.iter().map(|f| f.delay).sum();
        let index = if total.is_zero() || frames.len() == 1 {
            0
        } else {
            let mut t = Duration::from_nanos((elapsed.as_nanos() % total.as_nanos()).nearest());
            frames
                .iter()
                .position(|f| {
                    let here = t < f.delay;
                    t = t.saturating_sub(f.delay);
                    here
                })
                .unwrap_or(0)
        };
        let frame = &mut frames[index];
        if frame.texture.is_none() {
            // RGBA bytes are ABGR8888 in DRM's little-endian naming.
            match renderer.import_memory(
                &frame.rgba,
                Fourcc::Abgr8888,
                frame.size.to_buffer(1, Transform::default()),
                false,
            ) {
                Ok(texture) => frame.texture = Some(texture),
                Err(e) => {
                    warn!(error = %e, "cannot upload cursor");
                    return None;
                }
            }
        }
        Some((frame.texture.clone()?, frame.hotspot, frame.size, index))
    }
}
