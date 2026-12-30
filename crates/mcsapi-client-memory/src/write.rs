//! Copying a picture into a client's memory.

use smithay::{
    reexports::wayland_server::protocol::wl_buffer::WlBuffer,
    wayland::shm::with_buffer_contents_mut,
};

use crate::{Error, Layout, memory::Memory};

/// Some of a picture: what it shows from `at`, as far as `size` and the
/// picture reach.
#[derive(Clone, Copy, Debug)]
pub struct Part<'p> {
    /// The picture's red, green, blue and alpha bytes, row by row from the
    /// top, without gaps.
    pub rgba: &'p [u8],
    /// How many pixels a row of the picture has.
    pub width: usize,
    /// The first column and the first row of the part.
    pub at: (usize, usize),
    /// How many columns and rows it has.
    pub size: (usize, usize),
}

impl<'p> Part<'p> {
    /// Its rows, each at most `width` pixels.
    fn rows(&self, width: usize) -> impl Iterator<Item = &'p [[u8; 4]]> {
        let (pixels, _) = self.rgba.as_chunks::<4>();
        let ((left, top), (columns, rows)) = (self.at, self.size);
        pixels
            .chunks_exact(self.width.max(1))
            .skip(top)
            .take(rows)
            .map(move |row| row.get(left..).unwrap_or_default())
            .map(move |row| &row[..row.len().min(columns).min(width)])
    }
}

/// Copies `part` into the top left corner of `buffer`, as far as both reach.
/// # Errors
/// When the buffer is not shared memory, not of four bytes a pixel, or not
/// all within its memory, or the client cut its file short.
pub fn write(buffer: &WlBuffer, part: &Part<'_>) -> Result<(), Error> {
    with_buffer_contents_mut(buffer, |start, len, data| {
        // SAFETY: Smithay keeps the pool mapped for this call and locks out
        // its other users, and answers for bytes the client's file has lost.
        let memory = unsafe { Memory::new(start.cast_const(), len) }?;
        copy(&memory, &Layout::within(&data, len)?, part)
    })?
}

/// Copies `part` to where `layout` says in `memory`.
fn copy(memory: &Memory<'_>, layout: &Layout, part: &Part<'_>) -> Result<(), Error> {
    let (width, height) = layout.size();
    for (y, pixels) in part.rows(width).take(height).enumerate() {
        let row = layout.pixels(memory, y, pixels.len());
        let row = row.ok_or(Error::OutOfBounds)?;
        row.set(pixels, |pixel| layout.order.turn(pixel));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use smithay::{reexports::wayland_server::protocol::wl_shm::Format, wayland::shm::BufferData};

    use super::*;
    use crate::layout::tests::buffer;

    /// Copies from `at` of a picture of 3 by 2 pixels, each byte unlike the
    /// others, into `pool`.
    fn put(pool: &mut [u8; 20], data: &BufferData, at: (usize, usize)) {
        let rgba: Vec<u8> = (0..24).collect();
        let part = Part {
            rgba: &rgba,
            width: 3,
            at,
            size: (2, 2),
        };
        let layout = Layout::within(data, pool.len()).unwrap();
        // SAFETY: the pool is borrowed until the end and used only through
        // this.
        let memory = unsafe { Memory::new(pool.as_mut_ptr(), pool.len()) }.unwrap();
        copy(&memory, &layout, &part).unwrap();
    }

    #[test]
    fn a_region_is_copied_in_the_order_the_format_asks_for() {
        let mut pool = [255; 20];
        put(&mut pool, &buffer(Format::Xbgr8888, 2, 2), (1, 0));
        assert_eq!(pool[..10], [255, 255, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(pool[10..], [255, 16, 17, 18, 19, 20, 21, 22, 23, 255]);
        put(&mut pool, &buffer(Format::Argb8888, 2, 2), (1, 0));
        assert_eq!(pool[2..6], [6, 5, 4, 7]);
    }

    #[test]
    fn nothing_past_the_picture_or_the_buffer_is_copied() {
        let mut pool = [255; 20];
        put(&mut pool, &buffer(Format::Xbgr8888, 2, 2), (2, 1));
        assert_eq!(pool[..7], [255, 255, 20, 21, 22, 23, 255]);
        assert_eq!(pool[7..], [255; 13]);
        put(&mut pool, &buffer(Format::Xbgr8888, 1, 1), (0, 0));
        assert_eq!(pool[..7], [255, 255, 0, 1, 2, 3, 255]);
        put(&mut pool, &buffer(Format::Xbgr8888, 2, 2), (9, 9));
        assert_eq!(pool[..7], [255, 255, 0, 1, 2, 3, 255]);
    }
}
