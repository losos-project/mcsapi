//! Triangles.

use crate::{Color32, Pos2, Rect, TextureId};

/// A corner of a triangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    /// Where it is.
    pub pos: Pos2,
    /// Where that is in the picture, from 0 to 1.
    pub uv: Pos2,
    /// Its colour, or the picture's tint there.
    pub color: Color32,
}

/// Triangles that share a picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    /// The picture on them; plain without one.
    pub texture: Option<TextureId>,
    /// Their corners.
    pub vertices: Vec<Vertex>,
    /// Three for each triangle, in either direction.
    pub indices: Vec<u32>,
}

impl Mesh {
    /// Adds a corner without a picture, and returns its number.
    pub fn colored_vertex(&mut self, pos: Pos2, color: Color32) -> u32 {
        let uv = Pos2::ZERO;
        let number = u32::try_from(self.vertices.len()).unwrap_or(u32::MAX);
        self.vertices.push(Vertex { pos, uv, color });
        number
    }

    /// Adds a triangle between three corners.
    pub fn add_triangle(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }

    /// Whether there is nothing to draw.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// The box round its corners.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        let mut bounds = Rect::NOTHING;
        for vertex in &self.vertices {
            bounds.extend_with(vertex.pos);
        }
        bounds
    }

    /// Makes it `opacity` times as strong.
    pub(super) fn fade(&mut self, opacity: f32) {
        for vertex in &mut self.vertices {
            vertex.color = vertex.color.gamma_multiply(opacity);
        }
    }
}
