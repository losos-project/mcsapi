//! What can go wrong in a GL call.

use smithay::backend::renderer::gles::GlesError;

/// Why something was not made, uploaded, drawn or read.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The renderer or the frame is not the one the functions are of.
    #[error("this is another renderer's OpenGL context")]
    AnotherRenderer,
    /// The context is not the thread's current one any more.
    #[error("the OpenGL context is not current")]
    NotCurrent,
    /// The object was made in another context.
    #[error("the object is of another OpenGL context")]
    AnotherContext,
    /// Smithay could not make its context current.
    #[error(transparent)]
    Renderer(#[from] GlesError),
    /// The context made no object, or refused a shader.
    #[error("{0}")]
    Refused(String),
    /// A width or a height is past what GL counts to.
    #[error("{0} by {1} pixels are too many for OpenGL")]
    TooLarge(u32, u32),
    /// There are fewer bytes than the picture has pixels.
    #[error("the picture has {has} bytes and needs {needs}")]
    TooFewBytes {
        /// How many there are.
        has: usize,
        /// How many its size asks for.
        needs: usize,
    },
    /// The corners are no whole number of vertices.
    #[error("{bytes} bytes are not a whole number of vertices of {vertex}")]
    CutVertex {
        /// How many bytes the corners are.
        bytes: usize,
        /// How many bytes one vertex is.
        vertex: usize,
    },
    /// An index names a vertex that is not there.
    #[error("a triangle names vertex {index} of {vertices}")]
    NoSuchVertex {
        /// The index.
        index: u32,
        /// How many vertices there are.
        vertices: usize,
    },
}
