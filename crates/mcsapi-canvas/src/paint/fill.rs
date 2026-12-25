//! Filling and lining an outline with triangles.

use super::{Mesh, Vertex, outline::Outline};
use crate::{Color32, Pos2, Rect, TextureId};

/// What a mesh is filled with: a colour, and the picture under it.
#[derive(Clone, Copy)]
pub(super) struct Brush {
    pub(super) color: Color32,
    /// The picture, the part of it that shows, and the box that is in.
    pub(super) picture: Option<(TextureId, Rect, Rect)>,
}

impl Brush {
    fn vertex(&self, pos: Pos2, color: Color32) -> Vertex {
        let uv = self.picture.map_or(Pos2::ZERO, |(_, part, rect)| {
            let along = (pos - rect.min) / rect.size();
            let size = part.size();
            Pos2::new(part.min.x + along.x * size.x, part.min.y + along.y * size.y)
        });
        Vertex { pos, uv, color }
    }

    fn mesh(&self) -> Mesh {
        Mesh {
            texture: self.picture.map(|(texture, ..)| texture),
            ..Mesh::default()
        }
    }

    /// A box with sharp corners between pixels, which needs no soft edge.
    pub(super) fn quad(&self, rect: Rect) -> Mesh {
        let corners = [rect.min, rect.right_top(), rect.left_bottom(), rect.max];
        let mut mesh = self.mesh();
        mesh.vertices
            .extend(corners.map(|at| self.vertex(at, self.color)));
        mesh.indices.extend([0, 1, 2, 1, 2, 3]);
        mesh
    }

    /// What is inside `outline`, fading out over `soft` around its edge.
    pub(super) fn fill(&self, outline: &Outline, soft: f32) -> Mesh {
        let mut mesh = self.mesh();
        let count = outline.len();
        if count < 3 {
            return mesh;
        }
        let edges = [
            (-soft / 2.0, self.color),
            (soft / 2.0, Color32::TRANSPARENT),
        ];
        self.rings(&mut mesh, outline, edges);
        for i in 2..count {
            mesh.add_triangle(0, i - 1, i);
        }
        mesh
    }

    /// A line `width` wide along `outline`, soft at its edges.
    pub(super) fn line(&self, outline: &Outline, width: f32) -> Mesh {
        const SOFT: f32 = 1.0;
        let mut mesh = self.mesh();
        if outline.len() < 2 {
            return mesh;
        }
        let clear = Color32::TRANSPARENT;
        if width < SOFT {
            // Fainter rather than thinner than a pixel.
            let color = self.color.gamma_multiply(width / SOFT);
            let edges = [(SOFT, clear), (0.0, color), (-SOFT, clear)];
            self.rings(&mut mesh, outline, edges);
            return mesh;
        }
        let (inner, outer) = ((width - SOFT) / 2.0, f32::midpoint(width, SOFT));
        let edges = [
            (outer, clear),
            (inner, self.color),
            (-inner, self.color),
            (-outer, clear),
        ];
        self.rings(&mut mesh, outline, edges);
        if !outline.closed {
            Self::caps(&mut mesh, outline, outer, SOFT);
        }
        mesh
    }

    /// Joins copies of `outline`, each so far out and in its colour.
    fn rings<const N: usize>(
        &self,
        mesh: &mut Mesh,
        outline: &Outline,
        edges: [(f32, Color32); N],
    ) {
        let count = outline.len();
        for (out, color) in edges {
            let ring = outline.out(out).map(|at| self.vertex(at, color));
            mesh.vertices.extend(ring);
        }
        let joints = if outline.closed { count } else { count - 1 };
        let mut ring = 0;
        for _ in 1..N {
            for i in 0..joints {
                let (a, b) = (ring + i, ring + (i + 1) % count);
                mesh.add_triangle(a, b, a + count);
                mesh.add_triangle(b, a + count, b + count);
            }
            ring += count;
        }
    }

    /// Fades out both ends of the line in `mesh`, whose edges are four rings.
    fn caps(mesh: &mut Mesh, outline: &Outline, outer: f32, soft: f32) {
        let count = outline.len();
        let longer = outline.longer(soft);
        for end in [0, count - 1] {
            let corner = |out: f32| {
                let mut points = longer.out(out);
                if end == 0 {
                    points.next()
                } else {
                    points.last()
                }
            };
            let (Some(left), Some(right)) = (corner(outer), corner(-outer)) else {
                return;
            };
            let left = mesh.colored_vertex(left, Color32::TRANSPARENT);
            let right = mesh.colored_vertex(right, Color32::TRANSPARENT);
            let ring = |n: u32| n * count + end;
            mesh.add_triangle(left, ring(0), ring(1));
            mesh.add_triangle(left, ring(1), ring(2));
            mesh.add_triangle(left, ring(2), right);
            mesh.add_triangle(right, ring(2), ring(3));
        }
    }
}
