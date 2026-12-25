//! What the last frame drew, so that the next one draws only what changed.

use std::collections::{HashMap, VecDeque};

use mcsapi_scene::{damage::Seen, pass::Fingerprint};
use smithay::{
    backend::renderer::{element::Id, gles::GlesTexture},
    utils::{Physical, Rectangle},
};

#[derive(Default)]
pub(super) struct LastFrame {
    /// The offscreen frame, when [`Backend::offscreen`](super::Backend::offscreen).
    pub(super) scene: Option<GlesTexture>,
    /// What `scene` was drawn from, while it holds everything but the
    /// cursor. A frame that differs from it only in some meshes draws and
    /// copies only those and the cursor: a moved pointer costs the copy of two
    /// cursor-sized areas, a highlight or a typed letter the box around it.
    pub(super) fingerprint: Option<Fingerprint>,
    /// Where the cursor was drawn over the scene on the last frame copied
    /// to the screen, and what it showed ([`mcsapi_scene::cursor::Drawn::id`]).
    pub(super) cursor: Option<(Rectangle<i32, Physical>, u64)>,
    /// The areas each of the last frames copied to the screen changed, newest
    /// first. A screen buffer last drawn `n` frames ago is brought up to date
    /// by copying the areas of the `n - 1` frames since and of this one, which
    /// after a cursor-only frame is a few cursor-sized squares.
    pub(super) areas: VecDeque<Vec<Rectangle<i32, Physical>>>,
    /// Each surface as the scene last drew it, to tell what changed since.
    pub(super) surfaces: HashMap<Id, Seen>,
}
