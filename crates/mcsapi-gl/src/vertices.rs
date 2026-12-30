//! What a vertex is made of.

use std::ops::Range;

use crate::Error;

/// One of the things a vertex has, under the name the shaders call it by.
/// Those of one vertex follow one another without gaps.
#[derive(Clone, Copy, Debug)]
pub struct Attribute {
    /// What the vertex shader calls it.
    pub name: &'static str,
    /// Which numbers it is.
    pub numbers: Numbers,
}

/// The numbers an attribute is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Numbers {
    /// Two `f32`.
    Two,
    /// Four bytes, each a part of one.
    FourParts,
}

impl Numbers {
    /// How many there are.
    pub(crate) fn count(self) -> i32 {
        match self {
            Self::Two => 2,
            Self::FourParts => 4,
        }
    }

    /// What GL calls their kind.
    pub(crate) fn kind(self) -> u32 {
        match self {
            Self::Two => glow::FLOAT,
            Self::FourParts => glow::UNSIGNED_BYTE,
        }
    }

    /// Whether each is a part of one.
    pub(crate) fn parts(self) -> bool {
        self == Self::FourParts
    }

    /// How many bytes they take.
    fn bytes(self) -> u8 {
        match self {
            Self::Two => 8,
            Self::FourParts => 4,
        }
    }
}

/// Where each attribute starts in a vertex, and how many bytes one is.
pub(crate) fn layout(attributes: &[Attribute]) -> (Vec<(Attribute, i32)>, i32) {
    let mut size = 0;
    let starts = attributes
        .iter()
        .map(|&attribute| {
            let start = size;
            size += i32::from(attribute.numbers.bytes());
            (attribute, start)
        })
        .collect();
    (starts, size)
}

/// Checks that `corners` are whole vertices of `vertex` bytes, and that each
/// index names one of them. GL reads past the buffer for one that does not.
pub(crate) fn check(corners: &[u8], vertex: usize, indices: &[u32]) -> Result<(), Error> {
    if vertex == 0 || !corners.len().is_multiple_of(vertex) {
        let bytes = corners.len();
        return Err(Error::CutVertex { bytes, vertex });
    }
    let vertices = corners.len() / vertex;
    match indices.iter().copied().max() {
        Some(index) if index as usize >= vertices => Err(Error::NoSuchVertex { index, vertices }),
        _ => Ok(()),
    }
}

/// How many indices `range` has and at which byte they start, as GL counts,
/// if they are among `all`.
pub(crate) fn place(range: &Range<usize>, all: usize) -> Option<(i32, i32)> {
    let count = range.end.checked_sub(range.start)?;
    let start = range.start.checked_mul(size_of::<u32>())?;
    let place = (i32::try_from(count).ok()?, i32::try_from(start).ok()?);
    (range.end <= all).then_some(place)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attributes_follow_one_another() {
        let of = |name, numbers| Attribute { name, numbers };
        let all = [
            of("a_pos", Numbers::Two),
            of("a_uv", Numbers::Two),
            of("a_color", Numbers::FourParts),
        ];
        let (starts, size) = layout(&all);
        let starts: Vec<i32> = starts.iter().map(|(_, start)| *start).collect();
        assert_eq!((starts, size), (vec![0, 8, 16], 20));
    }

    #[test]
    fn an_index_past_the_vertices_is_refused() {
        assert!(check(&[0; 40], 20, &[0, 1, 1]).is_ok());
        assert!(check(&[], 20, &[]).is_ok());
        assert!(matches!(
            check(&[0; 40], 20, &[0, 2, 1]),
            Err(Error::NoSuchVertex {
                index: 2,
                vertices: 2
            })
        ));
        assert!(check(&[], 20, &[0]).is_err());
        assert!(check(&[0; 39], 20, &[0]).is_err());
        assert!(check(&[0; 40], 0, &[0]).is_err());
    }

    #[test]
    fn a_range_past_the_indices_has_no_place() {
        assert_eq!(place(&(3..6), 6), Some((3, 12)));
        assert_eq!(place(&(3..7), 6), None);
        let backwards = Range { start: 5, end: 3 };
        assert_eq!(place(&backwards, 6), None);
        assert_eq!(place(&(usize::MAX - 1..usize::MAX), usize::MAX), None);
    }
}
