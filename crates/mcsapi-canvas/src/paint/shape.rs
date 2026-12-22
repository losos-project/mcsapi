//! What can be painted.

use super::{Mesh, Stroke, StrokeKind};
use crate::{Color32, Pos2, Rect, TextureId, Vec2};

/// How round a box's corners are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Radii {
    /// The top-left one.
    pub nw: f32,
    /// The top-right one.
    pub ne: f32,
    /// The bottom-left one.
    pub sw: f32,
    /// The bottom-right one.
    pub se: f32,
}

impl Radii {
    /// Changes each.
    pub(super) fn map(self, change: impl Fn(f32) -> f32) -> Self {
        Self {
            nw: change(self.nw),
            ne: change(self.ne),
            sw: change(self.sw),
            se: change(self.se),
        }
    }
}

impl From<f32> for Radii {
    fn from(all: f32) -> Self {
        Self {
            nw: all,
            ne: all,
            sw: all,
            se: all,
        }
    }
}

impl From<u8> for Radii {
    fn from(all: u8) -> Self {
        f32::from(all).into()
    }
}

/// A filled box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectShape {
    /// Where it is.
    pub rect: Rect,
    /// Its corners.
    pub radii: Radii,
    /// Its colour, or its picture's tint.
    pub fill: Color32,
    /// How wide its edge fades out, half of it on either side.
    pub blur: f32,
    /// What it shows, and which part of that.
    pub picture: Option<(TextureId, Rect)>,
}

impl RectShape {
    /// A plain box.
    #[must_use]
    pub fn filled(rect: Rect, radii: impl Into<Radii>, fill: Color32) -> Self {
        Self {
            rect,
            radii: radii.into(),
            fill,
            blur: 0.0,
            picture: None,
        }
    }

    /// It showing the part `uv` of a picture.
    #[must_use]
    pub fn with_texture(self, texture: TextureId, uv: Rect) -> Self {
        Self {
            picture: Some((texture, uv)),
            ..self
        }
    }
}

/// A box's shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    /// How far it falls.
    pub offset: Vec2,
    /// How soft it is.
    pub blur: f32,
    /// Its colour.
    pub color: Color32,
}

impl Shadow {
    /// The shadow of `rect`.
    #[must_use]
    pub fn as_shape(&self, rect: Rect, radii: impl Into<Radii>) -> RectShape {
        RectShape {
            blur: self.blur,
            ..RectShape::filled(rect.translate(self.offset), radii, self.color)
        }
    }
}

/// A box's border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameShape {
    /// The box.
    pub rect: Rect,
    /// Its corners.
    pub radii: Radii,
    /// The line around it.
    pub stroke: Stroke,
    /// On which side of the box's edge that is.
    pub kind: StrokeKind,
}

/// Something painted.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A box.
    Rect(RectShape),
    /// A box's border.
    Frame(FrameShape),
    /// A line from point to point, back to the first if it is closed.
    Line {
        /// The points.
        points: Vec<Pos2>,
        /// The line between them.
        stroke: Stroke,
        /// Whether it ends where it starts.
        closed: bool,
    },
    /// What is inside points that go round it.
    Polygon {
        /// The points.
        points: Vec<Pos2>,
        /// What is inside.
        fill: Color32,
    },
    /// A disc.
    Disc {
        /// Its middle.
        center: Pos2,
        /// From there to its edge.
        radius: f32,
        /// What is inside.
        fill: Color32,
    },
    /// A circle.
    Circle {
        /// Its middle.
        center: Pos2,
        /// From there to the inner edge of the line.
        radius: f32,
        /// The line.
        stroke: Stroke,
    },
    /// Triangles.
    Mesh(Mesh),
}

impl Shape {
    /// Makes it `opacity` times as strong.
    pub(super) fn fade(&mut self, opacity: f32) {
        let color = match self {
            Self::Rect(shape) => &mut shape.fill,
            Self::Frame(shape) => &mut shape.stroke.color,
            Self::Line { stroke, .. } | Self::Circle { stroke, .. } => &mut stroke.color,
            Self::Polygon { fill, .. } | Self::Disc { fill, .. } => fill,
            Self::Mesh(mesh) => return mesh.fade(opacity),
        };
        *color = color.gamma_multiply(opacity);
    }
}

/// Something of which only what is in a box is seen.
#[derive(Clone, Debug, PartialEq)]
pub struct Clipped<T> {
    /// The box.
    pub clip: Rect,
    /// What is seen of.
    pub what: T,
}
