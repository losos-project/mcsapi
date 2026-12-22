//! What comes out of a frame.

use accesskit::TreeUpdate;

use crate::{Clipped, Mesh, Shape, TextureChange};

/// What a frame painted.
#[derive(Debug)]
pub struct Drawn {
    /// The shapes, bottom to top.
    pub shapes: Vec<Clipped<Shape>>,
    /// What to do with the pictures first.
    pub textures: Vec<TextureChange>,
    /// What a screen reader is told.
    pub access: TreeUpdate,
}

impl Drawn {
    /// The triangles to draw, bottom to top.
    #[must_use]
    pub fn meshes(self) -> Vec<Clipped<Mesh>> {
        let shapes = self.shapes.into_iter();
        shapes.filter_map(Clipped::<Shape>::mesh).collect()
    }
}
