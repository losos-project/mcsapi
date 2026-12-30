//! Memory that another process may write to at any moment.

use std::{
    ops::Range,
    sync::atomic::{AtomicU8, AtomicU32, Ordering::Relaxed},
};

use crate::Error;

/// Bytes a client shares, each read and written atomically: what a client
/// writes at the same time changes the values and nothing else.
#[derive(Clone, Copy)]
pub(crate) struct Memory<'m> {
    bytes: &'m [AtomicU8],
}

impl<'m> Memory<'m> {
    /// The `len` bytes at `start`.
    /// # Safety
    /// For as long as `'m`, they are mapped for reading, and for writing if
    /// [`Memory::set`] is used, and this process uses them only through
    /// `Memory`. The client may do with them what it wants.
    /// # Errors
    /// When there is no memory, which is what Smithay keeps when a pool could
    /// not grow.
    pub(crate) unsafe fn new(start: *const u8, len: usize) -> Result<Self, Error> {
        if start.is_null() {
            return Err(Error::OutOfBounds);
        }
        // SAFETY: the caller guarantees the bytes, and an atomic byte is laid
        // out as a byte and may change while it is borrowed.
        let bytes = unsafe { std::slice::from_raw_parts(start.cast::<AtomicU8>(), len) };
        Ok(Self { bytes })
    }

    /// The bytes of `range`, if they are all there.
    pub(crate) fn part(&self, range: Range<usize>) -> Option<Self> {
        Some(Self {
            bytes: self.bytes.get(range)?,
        })
    }

    /// Copies its pixels out, each changed by `turn`.
    pub(crate) fn get(&self, turn: impl Fn([u8; 4]) -> [u8; 4], out: &mut Vec<u8>) {
        if let Some(words) = self.words() {
            let pixels = words.iter().map(|word| word.load(Relaxed).to_ne_bytes());
            out.extend(pixels.flat_map(turn));
        } else {
            let (pixels, _) = self.bytes.as_chunks::<4>();
            for pixel in pixels {
                out.extend(turn(pixel.each_ref().map(|byte| byte.load(Relaxed))));
            }
        }
    }

    /// Copies `pixels` in, each changed by `turn`, as far as both reach.
    pub(crate) fn set(&self, pixels: &[[u8; 4]], turn: impl Fn([u8; 4]) -> [u8; 4]) {
        if let Some(words) = self.words() {
            for (word, pixel) in words.iter().zip(pixels) {
                word.store(u32::from_ne_bytes(turn(*pixel)), Relaxed);
            }
        } else {
            for (to, pixel) in self.bytes.as_chunks::<4>().0.iter().zip(pixels) {
                for (byte, value) in to.iter().zip(turn(*pixel)) {
                    byte.store(value, Relaxed);
                }
            }
        }
    }

    /// The same memory four bytes at a time, which is much faster, where it
    /// starts and ends at a multiple of four. Almost every buffer does.
    fn words(&self) -> Option<&'m [AtomicU32]> {
        // SAFETY: four atomic bytes are laid out as one atomic number, any
        // bytes are one, and `align_to` minds the alignment. The bytes are
        // not used one by one while the numbers are borrowed.
        let (before, words, after) = unsafe { self.bytes.align_to::<AtomicU32>() };
        (before.is_empty() && after.is_empty()).then_some(words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_numbers_and_single_bytes_copy_the_same() {
        let mut pool = [0_u32; 4];
        // SAFETY: the pool lives until the end and is used only through this.
        let memory = unsafe { Memory::new(pool.as_mut_ptr().cast(), 16) }.unwrap();
        let pixels = [[1, 2, 3, 4], [5, 6, 7, 8]];
        for start in 0..8 {
            let part = memory.part(start..start + 8).unwrap();
            assert_eq!(part.words().is_some(), start % 4 == 0);
            part.set(&pixels, |[r, g, b, a]| [b, g, r, a]);
            let mut out = Vec::new();
            part.get(|pixel| pixel, &mut out);
            assert_eq!(out, [3, 2, 1, 4, 7, 6, 5, 8]);
        }
        assert!(memory.part(9..17).is_none());
    }

    #[test]
    fn a_pool_that_is_gone_is_refused() {
        // SAFETY: null is refused before it is used.
        assert!(unsafe { Memory::new(std::ptr::null(), 0) }.is_err());
    }
}
