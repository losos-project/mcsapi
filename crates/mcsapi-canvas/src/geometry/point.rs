//! A place, and the way from one to another.

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pos2 {
    /// From the left.
    pub x: f32,
    /// From the top.
    pub y: f32,
}

/// How far one place is from another, or how large something is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    /// To the right.
    pub x: f32,
    /// Down.
    pub y: f32,
}

impl Pos2 {
    /// The place `x` from the left and `y` from the top.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// The top-left corner of the screen.
    pub const ZERO: Self = Pos2::new(0.0, 0.0);

    /// How far it is from the top-left corner.
    #[must_use]
    pub const fn to_vec2(self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }

    /// The nearest place between pixels.
    #[must_use]
    pub fn round(self) -> Self {
        Pos2::new(self.x.round(), self.y.round())
    }

    /// How far `other` is, as the crow flies.
    #[must_use]
    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }
}

impl Vec2 {
    /// `x` to the right and `y` down.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Nowhere.
    pub const ZERO: Self = Vec2::new(0.0, 0.0);

    /// As far down as to the right.
    #[must_use]
    pub const fn splat(both: f32) -> Self {
        Vec2::new(both, both)
    }

    /// The place that far from the top-left corner.
    #[must_use]
    pub const fn to_pos2(self) -> Pos2 {
        Pos2::new(self.x, self.y)
    }

    /// How long it is.
    #[must_use]
    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// The smaller of the two.
    #[must_use]
    pub fn min_elem(self) -> f32 {
        self.x.min(self.y)
    }

    /// The same way, one long; nowhere stays nowhere.
    pub(crate) fn unit(self) -> Self {
        let length = self.length();
        if length > 0.0 { self / length } else { self }
    }

    /// Turned a quarter: what is on the left of someone going this way.
    pub(crate) const fn left(self) -> Self {
        Vec2::new(self.y, -self.x)
    }
}

impl Add<Vec2> for Pos2 {
    type Output = Self;
    fn add(self, by: Vec2) -> Self {
        Pos2::new(self.x + by.x, self.y + by.y)
    }
}

impl Sub<Vec2> for Pos2 {
    type Output = Self;
    fn sub(self, by: Vec2) -> Self {
        Pos2::new(self.x - by.x, self.y - by.y)
    }
}

impl Sub for Pos2 {
    type Output = Vec2;
    fn sub(self, from: Self) -> Vec2 {
        Vec2::new(self.x - from.x, self.y - from.y)
    }
}

impl AddAssign<Vec2> for Pos2 {
    fn add_assign(&mut self, by: Vec2) {
        *self = *self + by;
    }
}

impl SubAssign<Vec2> for Pos2 {
    fn sub_assign(&mut self, by: Vec2) {
        *self = *self - by;
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, by: Self) -> Self {
        Vec2::new(self.x + by.x, self.y + by.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, by: Self) {
        *self = *self + by;
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, by: Self) -> Self {
        Vec2::new(self.x - by.x, self.y - by.y)
    }
}

impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self {
        Vec2::new(-self.x, -self.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, by: f32) -> Self {
        Vec2::new(self.x * by, self.y * by)
    }
}

impl Div<f32> for Vec2 {
    type Output = Self;
    fn div(self, by: f32) -> Self {
        Vec2::new(self.x / by, self.y / by)
    }
}

impl Div for Vec2 {
    type Output = Self;
    fn div(self, by: Self) -> Self {
        Vec2::new(self.x / by.x, self.y / by.y)
    }
}
