//! Drawing a [`Pass`] with GL.

use std::collections::HashMap;

use mcsapi_canvas::{Clipped, Filter, Mesh, TextureChange, TextureId};
use mcsapi_gl::{Current, Edge, Error, Part, Pixels, Texture};
use mcsapi_nearest::Nearest;
use tracing::warn;

use crate::pass::Pass;

mod program;

/// The program that draws meshes, and every picture on them.
pub struct Painter {
    program: program::Program,
    /// What a mesh without a picture shows: one white pixel.
    plain: Texture,
    textures: HashMap<TextureId, Texture>,
    /// Pictures nobody holds any more, which this frame may still show.
    gone: Vec<TextureId>,
}

impl Painter {
    /// A painter that draws in the context of `gl`.
    /// # Errors
    /// When the context cannot make the painter's program or its texture.
    pub fn new(gl: &Current<'_>) -> Result<Self, Error> {
        let white = Pixels {
            size: [1, 1],
            rgba: &[255; 4],
        };
        Ok(Self {
            program: program::Program::new(gl)?,
            plain: Texture::new(gl, white, Edge::Clamp)?,
            textures: HashMap::new(),
            gone: Vec::new(),
        })
    }

    /// Brings pictures up to date, before anything of the frame is drawn.
    /// The ones to forget stay until [`Painter::forget`].
    pub fn update(&mut self, gl: &Current<'_>, changes: &[TextureChange]) {
        for change in changes {
            let (id, image, filter) = match change {
                TextureChange::Set { id, image, filter } => (*id, image, filter),
                TextureChange::Free(id) => {
                    self.gone.push(*id);
                    continue;
                }
            };
            let past = match filter {
                Filter::Smooth => Edge::Clamp,
                Filter::Tiled => Edge::Repeat,
            };
            let pixels = Pixels {
                size: image.size().map(Nearest::nearest),
                rgba: image.rgba(),
            };
            match Texture::new(gl, pixels, past) {
                Ok(texture) => self.keep(gl, id, texture),
                Err(error) => warn!(%error, "a picture's texture could not be made"),
            }
        }
    }

    /// Forgets the pictures nobody holds, once the frame is drawn.
    pub fn forget(&mut self, gl: &Current<'_>) {
        for id in std::mem::take(&mut self.gone) {
            self.free(gl, id);
        }
    }

    /// Shows `texture` as `id`, instead of what was.
    pub fn keep(&mut self, gl: &Current<'_>, id: TextureId, texture: Texture) {
        if let Some(old) = self.textures.insert(id, texture) {
            old.delete(gl);
        }
    }

    /// Forgets `id`.
    pub fn free(&mut self, gl: &Current<'_>, id: TextureId) {
        if let Some(texture) = self.textures.remove(&id) {
            texture.delete(gl);
        }
    }

    /// Draws a layer into the bound framebuffer. Leaves GL state behind.
    /// # Errors
    /// When a mesh names corners it does not have, or `gl` is another
    /// context than the painter's.
    pub fn draw(
        &self,
        gl: &Current<'_>,
        screen: [u32; 2],
        Pass(meshes): &Pass,
    ) -> Result<(), Error> {
        let shown: Vec<_> = meshes
            .iter()
            .filter_map(|mesh| Some((self.texture(&mesh.what)?, mesh)))
            .collect();
        if shown.is_empty() {
            return Ok(());
        }
        let (mut parts, mut from) = (Vec::new(), 0);
        for part in shown.chunk_by(|a, b| a.0 == b.0 && a.1.clip == b.1.clip) {
            let (texture, Clipped { clip, .. }) = part[0];
            let count: usize = part.iter().map(|(_, mesh)| mesh.what.indices.len()).sum();
            let corners = [clip.min.x, clip.min.y, clip.max.x, clip.max.y];
            let corners = corners.map(|side| side.round().nearest());
            if let Some(within) = program::Program::scissor(screen, corners) {
                let indices = from..from + count;
                parts.push(Part {
                    texture,
                    within,
                    indices,
                });
            }
            from += count;
        }
        let meshes = shown.iter().map(|(_, mesh)| &mesh.what);
        self.program.draw(gl, screen, meshes, &parts)
    }

    /// Whether it has what `mesh` shows.
    #[must_use]
    pub fn can_draw(&self, mesh: &Mesh) -> bool {
        self.texture(mesh).is_some()
    }

    /// The mesh's picture, unless that is gone or was never made.
    fn texture(&self, mesh: &Mesh) -> Option<Texture> {
        let Some(id) = mesh.texture else {
            return Some(self.plain);
        };
        self.textures.get(&id).copied()
    }
}
