//! The part of the frame one display shows, copied onto its buffers.

use mcsapi_nearest::Nearest;
use smithay::{
    backend::renderer::{
        Bind, Color32F, Frame, Renderer, Texture,
        gles::{GlesRenderer, GlesTexture},
    },
    utils::{Buffer, Physical, Rectangle, Size, Transform},
};

use super::{QUEUED_FRAMES, Result, displays::Display, present::Damage};
use mcsapi_scene::{cursor::Drawn, surfaces::draw_cursor};

/// Where a display stands with the frame about to be copied to it.
pub(super) enum Turn {
    /// Nothing in its part changed since the frame it shows.
    Same,
    /// It has its frames queued already.
    Full,
    /// It takes the frame.
    Takes,
}

impl Display {
    fn size(&self) -> Size<i32, Physical> {
        let (w, h) = self.mode().size();
        (i32::from(w), i32::from(h)).into()
    }

    /// Whether `frame` goes to this display now.
    pub(super) fn turn(&self, frame: u64, damage: Damage<'_>) -> Turn {
        let same = self.shown.front().is_some_and(|last| {
            damage(Self::age(frame, *last))
                .into_iter()
                .all(|changed| !changed.overlaps(self.area()))
        });
        if same {
            Turn::Same
        } else if self.queued.len() >= QUEUED_FRAMES {
            Turn::Full
        } else {
            Turn::Takes
        }
    }

    /// How many frames old the one numbered `shown` is.
    fn age(frame: u64, shown: u64) -> usize {
        frame.saturating_sub(shown).nearest()
    }

    /// Where the next buffer needs the scene copied, in the display's own
    /// pixels. The buffer showed the frame before `buffers` others here.
    fn outdated(
        &self,
        frame: u64,
        buffers: usize,
        damage: Damage<'_>,
    ) -> Option<Vec<Rectangle<i32, Physical>>> {
        let shown = self.shown.get(buffers.checked_sub(1)?)?;
        let parts = damage(Self::age(frame, *shown))
            .into_iter()
            .filter_map(|changed| changed.intersection(self.area()))
            .map(|mut part| {
                part.loc -= self.area().loc;
                part
            });
        Some(parts.collect())
    }

    /// Copies this display's part of `scene` onto its next scanout buffer,
    /// scaled to fit with its aspect kept where it is another size, and
    /// queues the buffer for the next vblank.
    pub(super) fn copy(
        &mut self,
        renderer: &mut GlesRenderer,
        scene: &GlesTexture,
        transform: Transform,
        cursor: Option<&Drawn>,
        frame_number: u64,
        damage: Damage<'_>,
    ) -> Result {
        let (size, area) = (self.size(), self.area());
        let full = Rectangle::from_size(size);
        let dst = Part(area).fit(size);
        let (mut dmabuf, age) = self.surface.next_buffer()?;
        // A frame the display's own size is copied where it changed; one
        // fitted to a display of another size, in whole.
        let exact = area.size == size;
        let damage = exact
            .then(|| self.outdated(frame_number, age.into(), damage))
            .flatten()
            .unwrap_or_else(|| vec![full]);
        let mut framebuffer = renderer.bind(&mut dmabuf)?;
        let mut frame = renderer.render(&mut framebuffer, size, Transform::Normal)?;
        // The bars beside or under a frame of another shape.
        if dst != full {
            frame.clear(Color32F::new(0.0, 0.0, 0.0, 1.0), &[full])?;
        }
        Frame::render_texture_from_to(
            &mut frame,
            scene,
            Part(area).in_texture(scene.size()).to_f64(),
            dst,
            // Relative to `dst`, which is the display here, or all of it.
            &damage,
            &[],
            transform,
            1.0,
        )?;
        // The pointer goes over the scene where that is shown pixel for
        // pixel: a display that shows it scaled has no place for a cursor's
        // surfaces, which are drawn in the scene's coordinates.
        if let Some(cursor) = cursor.filter(|_| exact) {
            draw_cursor(&mut frame, cursor, area.loc)?;
        }
        let sync = frame.finish()?;
        drop(framebuffer);
        // The fence goes with the buffer: the flip waits on it in the kernel
        // (`IN_FENCE_FD`), or Smithay waits on it here where the plane takes
        // no fence. Nothing relies on the driver ordering the flip after the
        // drawing by itself.
        self.surface.queue_buffer(Some(sync), Some(damage), ())?;
        self.shown.push_front(frame_number);
        self.shown.truncate(QUEUED_FRAMES + 2);
        Ok(())
    }
}

/// A part of the screen, or of a display.
struct Part(Rectangle<i32, Physical>);

impl Part {
    /// Where it is in the scene's texture, whose rows run from the bottom
    /// (see `OFFSCREEN_COPY` in the compositor).
    fn in_texture(&self, scene: Size<i32, Buffer>) -> Rectangle<i32, Buffer> {
        let Rectangle { loc, size } = self.0;
        Rectangle::new(
            (loc.x, scene.h - loc.y - size.h).into(),
            (size.w, size.h).into(),
        )
    }

    /// Where a frame this size goes on a display of size `screen`: as large
    /// as fits with its aspect kept, centred.
    fn fit(&self, screen: Size<i32, Physical>) -> Rectangle<i32, Physical> {
        let frame = self.0.size;
        let [fw, fh] = [frame.w, frame.h].map(|side| i64::from(side.max(1)));
        let [sw, sh] = [screen.w, screen.h].map(i64::from);
        // Full width if the frame is the wider of the two, else full height.
        let (wide, high) = if sw * fh <= sh * fw {
            (sw, sw * fh / fw)
        } else {
            (sh * fw / fh, sh)
        };
        let sides = [(sw - wide) / 2, (sh - high) / 2, wide, high];
        let [left, top, wide, high] = sides.map(Nearest::<i32>::nearest);
        Rectangle::new((left, top).into(), (wide, high).into())
    }
}

#[cfg(test)]
mod tests;
