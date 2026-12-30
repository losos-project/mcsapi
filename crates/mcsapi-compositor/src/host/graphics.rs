//! What frames are drawn with, made once there is a GL context.

use std::sync::Arc;

use mcsapi_canvas::TextureChange;
use mcsapi_gl::Gl;
use mcsapi_scene::{blurrer::Blurrer, paint::Painter, pictures::Pictures};

#[derive(Default)]
pub(super) struct Graphics {
    pub(super) gl: Option<Arc<Gl>>,
    /// Draws the chrome and the decorations.
    pub(super) painter: Option<Painter>,
    /// What to do with pictures before the next frame is drawn.
    pub(super) textures: Vec<TextureChange>,
    pub(super) blurrer: Option<Blurrer>,
    /// Set once creating the blurrer failed, so it isn't retried every frame.
    pub(super) blur_unavailable: bool,
    /// Where the windows are copied for [`Shell::window_pictures`].
    ///
    /// [`Shell::window_pictures`]: mcsapi_shell::Shell::window_pictures
    pub(super) pictures: Option<Pictures>,
    /// Whether the shell asked for them this frame.
    pub(super) wants_pictures: bool,
}
