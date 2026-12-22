//! A box.

use super::{Pos2, Vec2};

/// A box, from its top-left corner to its bottom-right one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Its top-left corner.
    pub min: Pos2,
    /// Its bottom-right corner.
    pub max: Pos2,
}

/// Which point of a box is meant: 0 is its left or top edge, 1 its right or
/// bottom one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Align2(Vec2);

impl Align2 {
    /// The middle.
    pub const CENTER_CENTER: Self = Self(Vec2::new(0.5, 0.5));
    /// The middle of the top edge.
    pub const CENTER_TOP: Self = Self(Vec2::new(0.5, 0.0));
    /// The middle of the bottom edge.
    pub const CENTER_BOTTOM: Self = Self(Vec2::new(0.5, 1.0));

    /// The box of `size` that has this point at `at`.
    #[must_use]
    pub fn anchor_size(self, at: Pos2, size: Vec2) -> Rect {
        let min = at - Vec2::new(size.x * self.0.x, size.y * self.0.y);
        Rect::from_min_size(min, size)
    }
}

impl Rect {
    /// A box nothing is in, which grows to whatever is added.
    pub const NOTHING: Self = Self {
        min: Pos2::new(f32::INFINITY, f32::INFINITY),
        max: Pos2::new(f32::NEG_INFINITY, f32::NEG_INFINITY),
    };
    /// A box everything is in.
    pub const EVERYTHING: Self = Self {
        min: Pos2::new(f32::NEG_INFINITY, f32::NEG_INFINITY),
        max: Pos2::new(f32::INFINITY, f32::INFINITY),
    };
    /// All of a picture, as [`crate::Painter::image`] counts it.
    pub const WHOLE: Self = Self {
        min: Pos2::ZERO,
        max: Pos2::new(1.0, 1.0),
    };

    /// The box between two corners.
    #[must_use]
    pub const fn from_min_max(min: Pos2, max: Pos2) -> Self {
        Self { min, max }
    }

    /// The box of `size` with its top-left corner at `min`.
    #[must_use]
    pub fn from_min_size(min: Pos2, size: Vec2) -> Self {
        let max = min + size;
        Self { min, max }
    }

    /// The box of `size` around `center`.
    #[must_use]
    pub fn from_center_size(center: Pos2, size: Vec2) -> Self {
        Self::from_min_size(center - size / 2.0, size)
    }

    /// Its left edge.
    #[must_use]
    pub const fn left(&self) -> f32 {
        self.min.x
    }

    /// Its right edge.
    #[must_use]
    pub const fn right(&self) -> f32 {
        self.max.x
    }

    /// Its top edge.
    #[must_use]
    pub const fn top(&self) -> f32 {
        self.min.y
    }

    /// Its bottom edge.
    #[must_use]
    pub const fn bottom(&self) -> f32 {
        self.max.y
    }

    /// How wide it is.
    #[must_use]
    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    /// How high it is.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }

    /// How wide and high it is.
    #[must_use]
    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    /// Its middle.
    #[must_use]
    pub fn center(&self) -> Pos2 {
        self.min + self.size() / 2.0
    }

    /// Its top-right corner.
    #[must_use]
    pub const fn right_top(&self) -> Pos2 {
        Pos2::new(self.max.x, self.min.y)
    }

    /// Its bottom-left corner.
    #[must_use]
    pub const fn left_bottom(&self) -> Pos2 {
        Pos2::new(self.min.x, self.max.y)
    }

    /// Whether there is anything in it.
    #[must_use]
    pub fn is_positive(&self) -> bool {
        self.min.x < self.max.x && self.min.y < self.max.y
    }

    /// Whether `at` is in it or on its edge.
    #[must_use]
    pub fn contains(&self, at: Pos2) -> bool {
        let across = self.min.x <= at.x && at.x <= self.max.x;
        across && self.min.y <= at.y && at.y <= self.max.y
    }

    /// It moved by `by`.
    #[must_use]
    pub fn translate(&self, by: Vec2) -> Self {
        Self::from_min_max(self.min + by, self.max + by)
    }

    /// It with every edge `by` further out.
    #[must_use]
    pub fn expand(&self, by: f32) -> Self {
        let by = Vec2::splat(by);
        Self::from_min_max(self.min - by, self.max + by)
    }

    /// It with every edge `by` further in.
    #[must_use]
    pub fn shrink(&self, by: f32) -> Self {
        self.expand(-by)
    }

    /// What is in both.
    #[must_use]
    pub fn intersect(&self, other: Self) -> Self {
        Self {
            min: Pos2::new(self.min.x.max(other.min.x), self.min.y.max(other.min.y)),
            max: Pos2::new(self.max.x.min(other.max.x), self.max.y.min(other.max.y)),
        }
    }

    /// The smallest box both are in.
    #[must_use]
    pub fn union(&self, other: Self) -> Self {
        Self {
            min: Pos2::new(self.min.x.min(other.min.x), self.min.y.min(other.min.y)),
            max: Pos2::new(self.max.x.max(other.max.x), self.max.y.max(other.max.y)),
        }
    }

    /// Grows it until `at` is in it.
    pub fn extend_with(&mut self, at: Pos2) {
        self.min = Pos2::new(self.min.x.min(at.x), self.min.y.min(at.y));
        self.max = Pos2::new(self.max.x.max(at.x), self.max.y.max(at.y));
    }

    /// It with its corners between pixels.
    #[must_use]
    pub fn round(&self) -> Self {
        Self::from_min_max(self.min.round(), self.max.round())
    }
}
