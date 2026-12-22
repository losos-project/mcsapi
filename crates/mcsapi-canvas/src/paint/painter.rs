//! What adds shapes to a layer.

use super::{Clipped, FrameShape, Mesh, Radii, RectShape, Shape, Stroke, StrokeKind};
use crate::{Canvas, Color32, Pos2, Rect, TextureId};

/// The layers, bottom to top. What is painted in one is over what was
/// painted in it before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Order {
    /// The chrome itself.
    #[default]
    Background,
    /// What floats over it.
    Middle,
    /// What is over the whole desktop until it is answered.
    Foreground,
    /// What is over that.
    Tooltip,
    /// What covers everything.
    Top,
}

/// Paints in one layer.
#[derive(Clone, Debug)]
pub struct Painter {
    canvas: Canvas,
    order: Order,
    clip: Rect,
    opacity: f32,
}

impl Painter {
    pub(crate) fn new(canvas: Canvas, order: Order, clip: Rect) -> Self {
        Self {
            canvas,
            order,
            clip,
            opacity: 1.0,
        }
    }

    /// The canvas it paints on.
    #[must_use]
    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    /// The same, seen only in `clip`.
    #[must_use]
    pub fn with_clip_rect(&self, clip: Rect) -> Self {
        Self {
            clip: self.clip.intersect(clip),
            ..self.clone()
        }
    }

    /// The same, `opacity` times as strong.
    #[must_use]
    pub fn faded(&self, opacity: f32) -> Self {
        Self {
            opacity: self.opacity * opacity,
            ..self.clone()
        }
    }

    /// Paints `shape`.
    pub fn add(&self, mut shape: Shape) {
        if self.opacity <= 0.0 || !self.clip.is_positive() {
            return;
        }
        if self.opacity < 1.0 {
            shape.fade(self.opacity);
        }
        let clip = self.clip;
        self.canvas.paint(self.order, Clipped { clip, what: shape });
    }

    /// Paints a box.
    pub fn rect(&self, shape: RectShape) {
        self.add(Shape::Rect(shape));
    }

    /// Fills a box.
    pub fn rect_filled(&self, rect: Rect, radii: impl Into<Radii>, fill: Color32) {
        self.rect(RectShape::filled(rect, radii, fill));
    }

    /// Paints a border.
    pub fn rect_stroke(
        &self,
        rect: Rect,
        radii: impl Into<Radii>,
        stroke: Stroke,
        kind: StrokeKind,
    ) {
        self.add(Shape::Frame(FrameShape {
            rect,
            radii: radii.into(),
            stroke,
            kind,
        }));
    }

    /// Paints the part `uv` of a picture, from 0 to 1.
    pub fn image(&self, texture: TextureId, rect: Rect, uv: Rect, tint: Color32) {
        self.rect(RectShape::filled(rect, 0.0, tint).with_texture(texture, uv));
    }

    /// Paints a line from point to point.
    pub fn line(&self, points: Vec<Pos2>, stroke: Stroke) {
        self.add(Shape::Line {
            points,
            stroke,
            closed: false,
        });
    }

    /// Paints a disc.
    pub fn circle_filled(&self, center: Pos2, radius: f32, fill: Color32) {
        self.add(Shape::Disc {
            center,
            radius,
            fill,
        });
    }

    /// Paints a circle.
    pub fn circle_stroke(&self, center: Pos2, radius: f32, stroke: Stroke) {
        self.add(Shape::Circle {
            center,
            radius,
            stroke,
        });
    }

    /// Paints triangles.
    pub fn mesh(&self, mesh: Mesh) {
        self.add(Shape::Mesh(mesh));
    }
}
