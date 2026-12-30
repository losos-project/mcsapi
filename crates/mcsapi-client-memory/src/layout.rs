//! Where the pixels of a buffer are in its memory.

use std::ops::Range;

use smithay::{
    reexports::wayland_server::protocol::{wl_buffer::WlBuffer, wl_shm::Format},
    wayland::shm::{BufferAccessError, BufferData, with_buffer_contents},
};

use crate::memory::Memory;

/// Why a buffer was not read or written.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Smithay has no memory for it, or the client cut its file short.
    #[error("the buffer's memory cannot be used: {0}")]
    Memory(String),
    /// Its pixels are not four bytes of red, green, blue and alpha.
    #[error("buffers of the format {0:?} are not copied")]
    Format(Format),
    /// Its numbers are below zero, overlap, or reach past its memory.
    #[error("the buffer's rows are not all in its memory")]
    OutOfBounds,
}

impl From<BufferAccessError> for Error {
    fn from(error: BufferAccessError) -> Self {
        Self::Memory(error.to_string())
    }
}

/// In which order a pixel's bytes are in memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Order {
    /// Blue, green, red, alpha.
    Bgra,
    /// Red, green, blue, alpha.
    Rgba,
}

impl Order {
    /// A pixel in one order as the other has it: the same swap both ways.
    pub(crate) fn turn(self, [r, g, b, a]: [u8; 4]) -> [u8; 4] {
        match self {
            Self::Bgra => [b, g, r, a],
            Self::Rgba => [r, g, b, a],
        }
    }
}

/// Where a buffer's rows are in its pool, and that they all are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    offset: usize,
    stride: usize,
    width: usize,
    height: usize,
    pub(crate) order: Order,
    /// Whether the fourth byte means nothing.
    pub(crate) opaque: bool,
}

impl Layout {
    /// How `buffer` is laid out.
    /// # Errors
    /// When it is not shared memory, not of four bytes a pixel, or not all
    /// within its memory.
    pub fn of(buffer: &WlBuffer) -> Result<Self, Error> {
        with_buffer_contents(buffer, |_, len, data| Self::within(&data, len))?
    }

    /// Its width and its height.
    #[must_use]
    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// The layout that `data` describes in a pool of `len` bytes.
    pub(crate) fn within(data: &BufferData, len: usize) -> Result<Self, Error> {
        let (order, opaque) = match data.format {
            Format::Argb8888 => (Order::Bgra, false),
            Format::Xrgb8888 => (Order::Bgra, true),
            Format::Abgr8888 => (Order::Rgba, false),
            Format::Xbgr8888 => (Order::Rgba, true),
            other => return Err(Error::Format(other)),
        };
        let side = |number| usize::try_from(number).map_err(|_| Error::OutOfBounds);
        let layout = Self {
            offset: side(data.offset)?,
            stride: side(data.stride)?,
            width: side(data.width)?,
            height: side(data.height)?,
            order,
            opaque,
        };
        let row = layout.width.checked_mul(4);
        let rows = layout.stride.checked_mul(layout.height);
        let end = rows.and_then(|rows| rows.checked_add(layout.offset));
        let fits = row.is_some_and(|row| row <= layout.stride) && end.is_some_and(|end| end <= len);
        fits.then_some(layout).ok_or(Error::OutOfBounds)
    }

    /// Where the first `width` pixels of row `y` are, if it has them.
    pub(crate) fn row(&self, y: usize, width: usize) -> Option<Range<usize>> {
        if y >= self.height || width > self.width {
            return None;
        }
        let start = self.offset + y * self.stride;
        Some(start..start + width * 4)
    }

    /// The row's pixels, if both it and the memory have them.
    pub(crate) fn pixels<'m>(
        &self,
        memory: &Memory<'m>,
        y: usize,
        width: usize,
    ) -> Option<Memory<'m>> {
        memory.part(self.row(y, width)?)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A buffer two bytes into its pool, with a byte between its rows.
    pub(crate) fn buffer(format: Format, width: i32, height: i32) -> BufferData {
        BufferData {
            offset: 2,
            width,
            height,
            stride: width * 4 + 1,
            format,
        }
    }

    #[test]
    fn every_row_has_to_be_in_the_pool() {
        let data = buffer(Format::Xbgr8888, 2, 2);
        assert_eq!(Layout::within(&data, 20).unwrap().size(), (2, 2));
        assert_eq!(Layout::within(&data, 19), Err(Error::OutOfBounds));
        assert_eq!(Layout::within(&data, 0), Err(Error::OutOfBounds));
    }

    #[test]
    fn numbers_a_client_made_up_are_refused() {
        let good = buffer(Format::Argb8888, 2, 2);
        let refused = |change: fn(&mut BufferData)| {
            let mut data = good;
            change(&mut data);
            Layout::within(&data, 20) == Err(Error::OutOfBounds)
        };
        assert!(refused(|data| data.offset = -1));
        assert!(refused(|data| data.stride = -9));
        assert!(refused(|data| data.stride = 7));
        assert!(refused(|data| data.width = i32::MAX));
        assert!(refused(|data| data.height = i32::MAX));
        assert!(refused(|data| {
            (data.stride, data.height, data.offset) = (i32::MAX, i32::MAX, i32::MAX);
        }));
    }

    #[test]
    fn formats_of_other_pixels_are_refused() {
        let data = buffer(Format::Rgb565, 2, 2);
        let refused = Err(Error::Format(Format::Rgb565));
        assert_eq!(Layout::within(&data, usize::MAX), refused);
    }
}
