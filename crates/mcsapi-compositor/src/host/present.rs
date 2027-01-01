//! Copying the offscreen scene to the screen, with the cursor over it.

use smithay::{
    backend::renderer::{Frame, Renderer, Texture},
    utils::{Physical, Rectangle, Size, Transform},
};

use super::{Host, Result, backend::Backend, readback::FrameCaptures, scene::Scene};
use mcsapi_scene::{cursor, surfaces::draw_cursor};
use mcsapi_shell::Shell;

/// What changed in the scene since it was last copied to the screen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Changed {
    /// Any of it.
    All,
    /// Only this area.
    Area(Rectangle<i32, Physical>),
    /// Nothing; only the cursor moved or changed.
    Cursor,
}

/// How the offscreen frame is turned when it is copied to the screen. It was
/// drawn as for a window, with raw GL painting row 0 at the bottom, and
/// smithay reads a texture with row 0 at the top, so the copy flips it back.
/// The frame's own transform (flipped for a window, normal for a scanout
/// buffer) accounts for the target, so the same flip serves both, and
/// `MCSAPI_OFFSCREEN=1` in a window shows what the bare seat will.
const OFFSCREEN_COPY: Transform = Transform::Flipped180;

/// How many frames' areas `LastFrame::areas` keeps: past triple
/// buffering's three, a buffer that old is copied in full anyway.
const PRESENTED_FRAMES: usize = 4;

impl<S: Shell> Host<S> {
    /// Copies the offscreen frame to the screen, and `cursor` over it: what
    /// `changed` says changed in it, where the cursor was and is, and what the
    /// screen buffer missed since it was last shown (its age).
    pub(super) fn present(
        &mut self,
        size: Size<i32, Physical>,
        cursor: Option<cursor::Drawn>,
        changed: Changed,
    ) -> Result {
        let screen = Rectangle::from_size(size);
        let Some(scene) = &self.last_frame.scene else {
            return Ok(());
        };
        let shown = cursor.as_ref().and_then(|c| c.area().map(|a| (a, c.id())));
        let full = changed == Changed::All;
        let changed: Vec<_> = match changed {
            Changed::All => vec![screen],
            Changed::Area(area) => std::iter::once(area)
                .chain(self.last_frame.cursor.iter().chain(&shown).map(|(a, _)| *a))
                .filter_map(|a| a.intersection(screen))
                .collect(),
            Changed::Cursor => self
                .last_frame
                .cursor
                .iter()
                .chain(&shown)
                .filter_map(|(a, _)| a.intersection(screen))
                .collect(),
        };
        // The areas to copy into a buffer the screen showed `age` frames
        // ago; all of it for a new buffer, or one older than the history.
        let presented = &self.last_frame.areas;
        let damage = |age: usize| -> Vec<Rectangle<i32, Physical>> {
            if full || age == 0 || age > presented.len() + 1 {
                return vec![screen];
            }
            presented
                .iter()
                .take(age - 1)
                .flatten()
                .chain(&changed)
                .copied()
                .collect()
        };
        let src = Rectangle::from_size(scene.size()).to_f64();
        match &mut self.backend {
            Backend::Winit(backend) => {
                let damage = damage(backend.buffer_age().unwrap_or(0));
                let (renderer, mut framebuffer) = backend.bind()?;
                let mut frame = renderer.render(&mut framebuffer, size, Transform::Flipped180)?;
                Frame::render_texture_from_to(
                    &mut frame,
                    scene,
                    src,
                    screen,
                    &damage,
                    &[],
                    OFFSCREEN_COPY,
                    1.0,
                )?;
                if let Some(cursor) = cursor {
                    draw_cursor(&mut frame, &cursor, (0, 0).into())?;
                }
                let _sync = frame.finish()?;
                drop(framebuffer);
                backend.submit(Some(&damage))?;
            }
            // To every display (see `kms.rs`).
            #[cfg(feature = "kms")]
            Backend::Kms(k) => {
                let presented = k.present(
                    scene,
                    OFFSCREEN_COPY,
                    self.timing.pending.take(),
                    cursor,
                    &damage,
                );
                if let Err(e) = presented {
                    // The buffers' ages no longer say what they hold.
                    self.last_frame.areas.clear();
                    return Err(e);
                }
            }
        }
        self.last_frame.areas.push_front(changed);
        self.last_frame.areas.truncate(PRESENTED_FRAMES);
        self.last_frame.cursor = shown;
        Ok(())
    }

    /// Puts the scene just drawn on the screen: copied, with `cursor` over it,
    /// where it was drawn offscreen, else as the window's next frame. `area`
    /// is what of it changed, or all of it.
    pub(super) fn show(
        &mut self,
        size: Size<i32, Physical>,
        cursor: Option<cursor::Drawn>,
        area: Option<Rectangle<i32, Physical>>,
    ) -> Result {
        if self.backend.offscreen() {
            return self.present(size, cursor, area.map_or(Changed::All, Changed::Area));
        }
        match &mut self.backend {
            Backend::Winit(backend) => backend.submit(Some(&[Rectangle::from_size(size)]))?,
            #[cfg(feature = "kms")]
            Backend::Kms(_) => {}
        }
        Ok(())
    }

    /// Nothing in the scene changed: at most the cursor moved.
    pub(super) fn move_cursor(
        &mut self,
        size: Size<i32, Physical>,
        cursor: cursor::Drawn,
    ) -> Result<(FrameCaptures, Scene)> {
        let moved = cursor.area().map(|a| (a, cursor.id()));
        if moved == self.last_frame.cursor {
            return Ok((FrameCaptures::default(), Scene::Unchanged));
        }
        self.present(size, Some(cursor), Changed::Cursor)?;
        Ok((FrameCaptures::default(), Scene::Cursor))
    }
}
