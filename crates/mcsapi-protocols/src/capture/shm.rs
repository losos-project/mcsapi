//! Which buffers a capture fits, and writing one in shared memory.

use smithay::{
    reexports::wayland_server::protocol::{wl_buffer::WlBuffer, wl_shm::Format},
    utils::{Logical, Rectangle},
    wayland::shm,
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

/// Whether the buffer is one a capture of `size` can go into: shm in a
/// format we write, or a dma-buf in one we draw into.
pub(super) fn fits(buffer: &WlBuffer, size: (i32, i32)) -> bool {
    if let Some(fits) = dmabuf_fits(buffer, size) {
        return fits;
    }
    shm::with_buffer_contents(buffer, |_, len, data| {
        data.width == size.0
            && data.height == size.1
            && data.stride >= data.width * 4
            && FORMATS.contains(&data.format)
            && (data.offset as usize + (data.stride * data.height) as usize) <= len
    })
    .unwrap_or(false)
}

/// Copies `rect` of `frame` into `buffer`.
pub(super) fn write(buffer: &WlBuffer, frame: &Capture, rect: Rectangle<i32, Logical>) -> bool {
    let result = shm::with_buffer_contents_mut(buffer, |ptr, len, data| {
        // SAFETY: Smithay hands out the pool's whole mapping, `len` bytes
        // long, for the duration of this call.
        let pool = unsafe { std::slice::from_raw_parts_mut(ptr, len) };
        let swap = matches!(data.format, Format::Xrgb8888 | Format::Argb8888);
        let src_row = frame.width as usize * 4;
        for y in 0..rect.size.h.min(data.height) {
            let src_y = (rect.loc.y + y) as usize;
            if src_y >= frame.height as usize {
                break;
            }
            let start = src_y * src_row + rect.loc.x as usize * 4;
            let width = (rect.size.w.min(data.width) as usize)
                .min(frame.width as usize - rect.loc.x as usize);
            let src = &frame.rgba[start..start + width * 4];
            let dst_start = data.offset as usize + y as usize * data.stride as usize;
            let Some(dst) = pool.get_mut(dst_start..dst_start + width * 4) else {
                break;
            };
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
    });
    result.is_ok()
}
