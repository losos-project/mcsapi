//! Which buffers a capture fits, and writing one in shared memory.

use mcsapi_client_memory::{Layout, Part};
use smithay::{
    reexports::wayland_server::protocol::{wl_buffer::WlBuffer, wl_shm::Format},
    utils::{Logical, Rectangle},
};
use tracing::warn;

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
    let size = (usize::try_from(size.0), usize::try_from(size.1));
    Layout::of(buffer).is_ok_and(|layout| {
        let (width, height) = layout.size();
        size == (Ok(width), Ok(height))
    })
}

/// Copies `rect` of `frame` into `buffer`, as far as both reach. A rectangle
/// that starts before the frame copies nothing.
pub(super) fn write(buffer: &WlBuffer, frame: &Capture, rect: Rectangle<i32, Logical>) -> bool {
    let Some(part) = part(frame, rect) else {
        return true;
    };
    let written = mcsapi_client_memory::write(buffer, &part);
    if let Err(error) = &written {
        warn!(%error, "cannot write a capture into its buffer");
    }
    written.is_ok()
}

fn part(frame: &Capture, rect: Rectangle<i32, Logical>) -> Option<Part<'_>> {
    let side = |number| usize::try_from(number).ok();
    Some(Part {
        rgba: &frame.rgba,
        width: frame.width as usize,
        at: (side(rect.loc.x)?, side(rect.loc.y)?),
        size: (side(rect.size.w)?, side(rect.size.h)?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rectangle_before_the_frame_has_no_part() {
        let frame = Capture {
            width: 3,
            height: 2,
            rgba: vec![0; 24],
        };
        let inside = part(&frame, Rectangle::new((1, 0).into(), (2, 2).into())).unwrap();
        assert_eq!((inside.at, inside.size), ((1, 0), (2, 2)));
        assert!(part(&frame, Rectangle::new((-1, 0).into(), (2, 2).into())).is_none());
    }
}
