//! Names that stay the same from frame to frame.

use std::hash::{DefaultHasher, Hash, Hasher};

/// The name of something on a canvas: a hash of what it was made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(u64);

impl Id {
    /// The name `source` stands for.
    #[must_use]
    pub fn new(source: impl Hash) -> Self {
        let mut hasher = DefaultHasher::new();
        source.hash(&mut hasher);
        Self(hasher.finish())
    }

    /// The name of a part of this.
    #[must_use]
    pub fn with(self, part: impl Hash) -> Self {
        Self::new((self.0, part))
    }

    /// It as a number, for an accessibility tree.
    #[must_use]
    pub fn value(self) -> u64 {
        self.0
    }

    /// The name with this [`Id::value`].
    #[must_use]
    pub fn from_value(value: u64) -> Self {
        Self(value)
    }
}
