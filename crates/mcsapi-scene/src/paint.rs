//! Drawing a [`Pass`] with GL.

use std::{collections::HashMap, sync::Arc};

use glow::HasContext as _;
use mcsapi_canvas::{Clipped, Filter, Mesh, TextureChange, TextureId};
use mcsapi_nearest::Nearest;
use tracing::warn;

use crate::{
    pass::Pass,
    textures::{Pixels, Textures},
};

mod program;

/// The program that draws meshes, and every picture on them.
pub struct Painter {
    gl: Arc<glow::Context>,
    program: program::Program,
    /// What a mesh without a picture shows: one white pixel.
    plain: glow::Texture,
    textures: HashMap<TextureId, glow::Texture>,
    /// Pictures nobody holds any more, which this frame may still show.
    gone: Vec<TextureId>,
}

impl Painter {
    /// # Safety
    /// `gl` must be current now and whenever the painter is used.
    /// # Errors
    /// When the context cannot make the painter's program or its texture.
    pub unsafe fn new(gl: Arc<glow::Context>) -> Result<Self, String> {
        let white = Pixels {
            size: [1, 1],
            rgba: &[255; 4],
        };
        // SAFETY: the caller guarantees a current context.
        let (program, plain) = unsafe {
            let program = program::Program::new(&gl)?;
            (program, Textures(&gl).make(white, glow::CLAMP_TO_EDGE)?)
        };
        Ok(Self {
            gl,
            program,
            plain,
            textures: HashMap::new(),
            gone: Vec::new(),
        })
    }

    /// Brings pictures up to date, before anything of the frame is drawn.
    /// The ones to forget stay until [`Painter::forget`].
    pub fn update(&mut self, changes: impl IntoIterator<Item = TextureChange>) {
        for change in changes {
            let (id, image, filter) = match change {
                TextureChange::Set { id, image, filter } => (id, image, filter),
                TextureChange::Free(id) => {
                    self.gone.push(id);
                    continue;
                }
            };
            let past = match filter {
                Filter::Smooth => glow::CLAMP_TO_EDGE,
                Filter::Tiled => glow::REPEAT,
            };
            let pixels = Pixels {
                size: image.size().map(Nearest::nearest),
                rgba: image.rgba(),
            };
            // SAFETY: the context is current, see `new`.
            match unsafe { Textures(&self.gl).make(pixels, past) } {
                Ok(texture) => self.keep(id, texture),
                Err(error) => warn!(%error, "a picture's texture could not be made"),
            }
        }
    }

    /// Forgets the pictures nobody holds, once the frame is drawn.
    pub fn forget(&mut self) {
        for id in std::mem::take(&mut self.gone) {
            self.free(id);
        }
    }

    /// Shows `texture` as `id`, instead of what was.
    pub fn keep(&mut self, id: TextureId, texture: glow::Texture) {
        if let Some(old) = self.textures.insert(id, texture) {
            // SAFETY: the context is current, and the texture was its own.
            unsafe { self.gl.delete_texture(old) };
        }
    }

    /// Forgets `id`.
    pub fn free(&mut self, id: TextureId) {
        if let Some(texture) = self.textures.remove(&id) {
            // SAFETY: as in `keep`.
            unsafe { self.gl.delete_texture(texture) };
        }
    }

    /// Draws a layer into the bound framebuffer. Leaves GL state behind.
    pub fn draw(&self, screen: [u32; 2], Pass(meshes): &Pass) {
        let shown: Vec<_> = meshes
            .iter()
            .filter_map(|mesh| Some((self.texture(&mesh.what)?, mesh)))
            .collect();
        if shown.is_empty() {
            return;
        }
        let meshes = shown.iter().map(|(_, mesh)| &mesh.what);
        // SAFETY: the context is current, see `new`.
        unsafe { self.program.load(&self.gl, screen, meshes) };
        let mut from = 0;
        for part in shown.chunk_by(|a, b| a.0 == b.0 && a.1.clip == b.1.clip) {
            let (texture, Clipped { clip, .. }) = part[0];
            let count: usize = part.iter().map(|(_, mesh)| mesh.what.indices.len()).sum();
            let corners = [clip.min.x, clip.min.y, clip.max.x, clip.max.y];
            let corners = corners.map(|side| side.round().nearest());
            // SAFETY: as above, and the texture is the context's.
            unsafe {
                program::Program::draw(&self.gl, screen, corners, texture, from..from + count);
            }
            from += count;
        }
    }

    /// The mesh's picture, unless that is gone or was never made.
    fn texture(&self, mesh: &Mesh) -> Option<glow::Texture> {
        let Some(id) = mesh.texture else {
            return Some(self.plain);
        };
        self.textures.get(&id).copied()
    }
}
