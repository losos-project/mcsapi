//! Which buffers a capture fits, and writing one in shared memory.

use smithay::{
    reexports::wayland_server::protocol::{wl_buffer::WlBuffer, wl_shm::Format},
    utils::{Logical, Rectangle},
    wayland::shm::{self, BufferData},
};

use super::dmabuf::dmabuf_fits;
use mcsapi_shell::Capture;

/// The shm formats a capture can be written in.
pub(super) const FORMATS: [Format; 4] = [
    Format::Xrgb8888,
    Format::Argb8888,
    Format::Xbgr8888,
    Format::Abgr8888,
];

/// Where a client's buffer is in its pool. A row is `width` pixels, and the
/// next one starts `stride` bytes on.
struct Layout {
    offset: usize,
    stride: usize,
    width: usize,
    height: usize,
}

impl Layout {
    /// None if one of the numbers is below zero.
    fn of(data: &BufferData) -> Option<Self> {
        Some(Self {
            offset: usize::try_from(data.offset).ok()?,
            stride: usize::try_from(data.stride).ok()?,
            width: usize::try_from(data.width).ok()?,
            height: usize::try_from(data.height).ok()?,
        })
    }

    /// Whether every row is in a pool of `bytes`.
    fn is_within(&self, bytes: usize) -> bool {
        self.stride >= self.width * 4 && self.offset + self.stride * self.height <= bytes
    }
}

/// Whether the buffer is one a capture of `size` can go into: shm in a
/// format we write, or a dma-buf in one we draw into.
pub(super) fn fits(buffer: &WlBuffer, size: (i32, i32)) -> bool {
    if let Some(fits) = dmabuf_fits(buffer, size) {
        return fits;
    }
    shm::with_buffer_contents(buffer, |_, len, data| {
        (data.width, data.height) == size
            && FORMATS.contains(&data.format)
            && Layout::of(&data).is_some_and(|layout| layout.is_within(len))
    })
    .unwrap_or(false)
}

/// Copies `rect` of `frame` into `buffer`.
pub(super) fn write(buffer: &WlBuffer, frame: &Capture, rect: Rectangle<i32, Logical>) -> bool {
    let result = shm::with_buffer_contents_mut(buffer, |ptr, len, data| {
        // SAFETY: Smithay hands out the pool's whole mapping, `len` bytes
        // long, for the duration of this call.
        let pool = unsafe { std::slice::from_raw_parts_mut(ptr, len) };
        copy_rows(pool, &data, frame, rect);
    });
    result.is_ok()
}

/// Copies `rect` of `frame` into the buffer that `data` describes, as far as
/// both reach. None if a number is below zero, which copies nothing.
fn copy_rows(
    pool: &mut [u8],
    data: &BufferData,
    frame: &Capture,
    rect: Rectangle<i32, Logical>,
) -> Option<()> {
    let to = Layout::of(data)?;
    let (left, top) = (
        usize::try_from(rect.loc.x).ok()?,
        usize::try_from(rect.loc.y).ok()?,
    );
    let (width, height) = (
        usize::try_from(rect.size.w).ok()?,
        usize::try_from(rect.size.h).ok()?,
    );
    let (frame_width, frame_height) = (frame.width as usize, frame.height as usize);
    let width = width.min(to.width).min(frame_width.saturating_sub(left));
    let rows = height.min(to.height).min(frame_height.saturating_sub(top));
    let swap = matches!(data.format, Format::Xrgb8888 | Format::Argb8888);
    for y in 0..rows {
        let start = ((top + y) * frame_width + left) * 4;
        let src = &frame.rgba[start..start + width * 4];
        let dst_start = to.offset + y * to.stride;
        let dst = pool.get_mut(dst_start..dst_start + width * 4)?;
        for (d, s) in dst
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(src.as_chunks::<4>().0)
        {
            // ARGB and XRGB are B, G, R, A in memory; ABGR and XBGR
            // are R, G, B, A, as read back.
            *d = if swap { [s[2], s[1], s[0], s[3]] } else { *s };
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of 3 by 2 pixels, each byte unlike the others.
    fn frame() -> Capture {
        Capture {
            width: 3,
            height: 2,
            rgba: (0..24).collect(),
        }
    }

    fn buffer(format: Format, width: i32, height: i32) -> BufferData {
        BufferData {
            offset: 2,
            width,
            height,
            stride: width * 4 + 1,
            format,
        }
    }

    #[test]
    fn a_region_is_copied_in_the_order_the_format_asks_for() {
        let region = Rectangle::new((1, 0).into(), (2, 2).into());
        let mut pool = [255; 20];
        copy_rows(&mut pool, &buffer(Format::Xbgr8888, 2, 2), &frame(), region);
        assert_eq!(pool[..10], [255, 255, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(pool[10..], [255, 16, 17, 18, 19, 20, 21, 22, 23, 255]);
        copy_rows(&mut pool, &buffer(Format::Argb8888, 2, 2), &frame(), region);
        assert_eq!(pool[2..6], [6, 5, 4, 7]);
    }

    #[test]
    fn nothing_past_the_frame_or_the_pool_is_copied() {
        let past = Rectangle::new((2, 1).into(), (2, 2).into());
        let mut pool = [255; 20];
        copy_rows(&mut pool, &buffer(Format::Xbgr8888, 2, 2), &frame(), past);
        assert_eq!(pool[..7], [255, 255, 20, 21, 22, 23, 255]);
        assert_eq!(pool[7..], [255; 13]);
        let layout = Layout::of(&buffer(Format::Xbgr8888, 2, 2)).unwrap();
        assert!(layout.is_within(20) && !layout.is_within(19));
        let mut negative = buffer(Format::Xbgr8888, 2, 2);
        negative.offset = -1;
        assert!(Layout::of(&negative).is_none());
    }
}
