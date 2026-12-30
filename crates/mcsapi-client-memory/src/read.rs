//! Copying a client's picture out of its memory.

use smithay::{
    reexports::wayland_server::protocol::wl_buffer::WlBuffer, wayland::shm::with_buffer_contents,
};

use crate::{Error, Layout, memory::Memory};

/// A picture of the compositor's own: red, green, blue and alpha bytes, row
/// by row from the top, without gaps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// How many pixels a row has.
    pub width: usize,
    /// How many rows there are.
    pub height: usize,
    /// Four bytes a pixel, premultiplied as the client's are.
    pub rgba: Vec<u8>,
}

/// Copies the picture in `buffer`. One whose format has no alpha is opaque.
/// # Errors
/// When the buffer is not shared memory, not of four bytes a pixel, or not
/// all within its memory, or the client cut its file short.
pub fn read(buffer: &WlBuffer) -> Result<Image, Error> {
    with_buffer_contents(buffer, |start, len, data| {
        // SAFETY: Smithay keeps the pool mapped for this call, locks out its
        // own writers, and answers for bytes the client's file has lost.
        let memory = unsafe { Memory::new(start, len) }?;
        copy(&memory, &Layout::within(&data, len)?)
    })?
}

/// The picture that `layout` finds in `memory`.
fn copy(memory: &Memory<'_>, layout: &Layout) -> Result<Image, Error> {
    let (width, height) = layout.size();
    // No more than the pool has, which `Layout` checked.
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        let row = layout.pixels(memory, y, width).ok_or(Error::OutOfBounds)?;
        row.get(
            |pixel| {
                let [r, g, b, a] = layout.order.turn(pixel);
                [r, g, b, if layout.opaque { 255 } else { a }]
            },
            &mut rgba,
        );
    }
    Ok(Image {
        width,
        height,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use smithay::{reexports::wayland_server::protocol::wl_shm::Format, wayland::shm::BufferData};

    use super::*;
    use crate::layout::tests::buffer;

    /// What is read of `data` in a pool of 0, 1, 2 and so on.
    fn read(data: &BufferData) -> Image {
        let pool: Vec<u8> = (0..20).collect();
        // SAFETY: the pool lives until the end and is only read.
        let memory = unsafe { Memory::new(pool.as_ptr(), pool.len()) }.unwrap();
        copy(&memory, &Layout::within(data, pool.len()).unwrap()).unwrap()
    }

    #[test]
    fn rows_come_out_as_red_green_blue_and_alpha() {
        let argb = read(&buffer(Format::Argb8888, 2, 2));
        assert_eq!((argb.width, argb.height), (2, 2));
        assert_eq!(argb.rgba[..8], [4, 3, 2, 5, 8, 7, 6, 9]);
        assert_eq!(argb.rgba[8..], [13, 12, 11, 14, 17, 16, 15, 18]);
        let abgr = read(&buffer(Format::Abgr8888, 1, 1));
        assert_eq!(abgr.rgba, [2, 3, 4, 5]);
    }

    #[test]
    fn a_format_without_alpha_is_opaque() {
        let xrgb = read(&buffer(Format::Xrgb8888, 1, 1));
        assert_eq!(xrgb.rgba, [4, 3, 2, 255]);
    }
}
