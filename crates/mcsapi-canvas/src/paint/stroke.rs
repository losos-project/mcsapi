//! Lines.

use crate::Color32;

/// How a line looks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stroke {
    /// How wide it is.
    pub width: f32,
    /// Its colour.
    pub color: Color32,
}

impl Stroke {
    /// A line this wide.
    #[must_use]
    pub const fn new(width: f32, color: Color32) -> Self {
        Self { width, color }
    }

    /// Whether nothing of it is seen.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.width <= 0.0 || self.color == Color32::TRANSPARENT
    }
}

/// On which side of a box's edge its border is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeKind {
    /// In the box.
    Inside,
    /// Half in it.
    Middle,
    /// Around it.
    Outside,
}

impl StrokeKind {
    /// How far a border `width` wide sticks out.
    pub(super) fn out(self, width: f32) -> f32 {
        match self {
            Self::Inside => 0.0,
            Self::Middle => width / 2.0,
            Self::Outside => width,
        }
    }
}
