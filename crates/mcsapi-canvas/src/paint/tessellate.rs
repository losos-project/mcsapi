//! Turning shapes into triangles.

use super::{
    Clipped, FrameShape, Mesh, Radii, RectShape, Shape, Stroke, StrokeKind, fill::Brush,
    outline::Outline,
};
use crate::{Color32, Rect, Vec2};

impl RectShape {
    /// How soft an edge is that should look sharp: one pixel.
    const SOFT: f32 = 1.0;

    fn mesh(&self) -> Mesh {
        // Sharp edges are between pixels; nothing is thinner than one.
        let mut rect = self.rect.round();
        let mut color = self.fill;
        for (from, to, whole) in [
            (rect.min.x, &mut rect.max.x, self.rect.width()),
            (rect.min.y, &mut rect.max.y, self.rect.height()),
        ] {
            if whole > 0.0 && whole < 1.0 {
                *to = from + 1.0;
                color = color.gamma_multiply(whole);
            }
        }
        if color == Color32::TRANSPARENT || !rect.is_positive() {
            return Mesh::default();
        }
        let brush = Brush {
            color,
            picture: self.picture.map(|(texture, part)| (texture, part, rect)),
        };
        let blur = self.blur.min(rect.size().min_elem() - 0.1);
        if blur > Self::SOFT {
            let radii = self.radii.map(|r| r + blur / 2.0);
            return brush.fill(&Outline::rect(rect, radii.smoother()), blur);
        }
        // A rule has no room for corners.
        if self.radii == Radii::default() || rect.size().min_elem() <= 2.0 {
            return brush.quad(rect);
        }
        brush.fill(&Outline::rect(rect, self.radii.smoother()), Self::SOFT)
    }
}

impl Radii {
    /// Round corners a little rounder, or they do not look it.
    fn smoother(self) -> Self {
        self.map(|r| if r > 0.0 { r + 0.4 } else { 0.0 })
    }
}

impl FrameShape {
    fn mesh(&self) -> Mesh {
        let Stroke { width, color } = self.stroke;
        if self.stroke.is_empty() {
            return Mesh::default();
        }
        let out = self.kind.out(width);
        let on_pixels = match self.kind {
            // A line an odd number of pixels wide is sharp around the middle
            // of one, and any other around an edge.
            StrokeKind::Middle if width.round().max(1.0) % 2.0 > 0.0 => {
                let half = Vec2::splat(0.5);
                self.rect.translate(-half).round().translate(half)
            }
            _ => self.rect.round(),
        };
        let outside = on_pixels.expand(out);
        if outside.size().min_elem() <= 2.0 * width {
            // All border.
            return RectShape::filled(outside, self.radii, color).mesh();
        }
        let brush = Brush {
            color,
            picture: None,
        };
        // Around the line; the least corner still has room for it inside.
        let round = |r: f32| {
            if r > 0.0 {
                (r + out + 0.4).max(width + 0.1)
            } else {
                0.0
            }
        };
        let around = Outline::rect(outside, self.radii.map(round));
        brush.line(&around.grown(-width / 2.0), width)
    }
}

impl Shape {
    fn mesh(self) -> Mesh {
        let plain = |color| Brush {
            color,
            picture: None,
        };
        match self {
            Self::Rect(shape) => shape.mesh(),
            Self::Frame(shape) => shape.mesh(),
            Self::Line { stroke, .. } | Self::Circle { stroke, .. } if stroke.is_empty() => {
                Mesh::default()
            }
            Self::Line {
                points,
                stroke,
                closed,
            } => {
                let outline = if closed {
                    Outline::round(points)
                } else {
                    Outline::along(points)
                };
                plain(stroke.color).line(&outline, stroke.width)
            }
            Self::Polygon { points, fill } => {
                plain(fill).fill(&Outline::round(points), RectShape::SOFT)
            }
            Self::Disc {
                center,
                radius,
                fill,
            } => plain(fill).fill(&Outline::circle(center, radius), RectShape::SOFT),
            Self::Circle {
                center,
                radius,
                stroke,
            } => {
                let line = Outline::circle(center, radius).grown(stroke.width / 2.0);
                plain(stroke.color).line(&line, stroke.width)
            }
            Self::Mesh(mesh) => mesh,
        }
    }
}

impl Clipped<Shape> {
    /// Its triangles, unless nothing of them is seen.
    pub(crate) fn mesh(self) -> Option<Clipped<Mesh>> {
        let clip: Rect = self.clip;
        let what = self.what.mesh();
        let seen = !what.is_empty() && what.bounds().intersect(clip).is_positive();
        seen.then_some(Clipped { clip, what })
    }
}
