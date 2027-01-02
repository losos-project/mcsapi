//! Drawing the scene: every layer of a frame, and the captures taken on the
//! way.

use mcsapi::WindowId;
use mcsapi_nearest::Nearest;
use smithay::{
    backend::renderer::{Bind, Color32F, Frame, Renderer},
    utils::{Physical, Rectangle, Scale, Size, Transform},
};

use super::{
    Host, Result, backend::Backend, blurs::redrawn_area, painted::Painted, readback::FrameCaptures,
    stage::Stage,
};
use mcsapi_protocols::capture::Captures;
use mcsapi_scene::{cursor, damage::surface_damage, surfaces::draw_cursor};
use mcsapi_shell::{Blur, Shell};

/// How much of the scene a frame draws again.
#[derive(Clone, Copy, Debug)]
pub(super) enum Extent {
    /// All of it.
    Everything,
    /// Where surfaces changed, and in the box the meshes changed in, if they
    /// did.
    Changes(Option<Rectangle<i32, Physical>>),
}

/// What [`Host::draw`] did with the scene.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Scene {
    /// Drew it, all of it or where it changed, and copied it to the screen.
    Drawn,
    /// Left it as it was and copied it with the cursor somewhere else.
    Cursor,
    /// Left it, and the screen, as they were.
    Unchanged,
}

impl<S: Shell> Host<S> {
    /// Draws a frame of `painted` and what clients show, and copies it to the
    /// screen.
    pub(super) fn draw(
        &mut self,
        size: Size<i32, Physical>,
        mut painted: Painted,
        cursor_drawn: cursor::Drawn,
        in_scene: bool,
        extent: Extent,
    ) -> Result<(FrameCaptures, Scene)> {
        let screen_px = [size.w, size.h].map(Nearest::nearest);
        let full = Rectangle::from_size(size);

        let offscreen = self.backend.offscreen();
        self.make_scene(size)?;
        self.learn_capture_formats();
        let blits = Captures::dmabuf_blits(self);
        // Windows a capture draws on their own, after the frame.
        let alone: Vec<WindowId> = self.windows.keys().copied().collect();
        let gl = self.gl()?;
        self.update_painter(&gl)?;
        let elements = self.gather_elements(&painted.placements);

        // What the surfaces changed since the scene was last drawn. Kept up
        // on every frame, and used on one that may redraw only part of it.
        let changed = surface_damage(
            &mut self.last_frame.surfaces,
            elements.all(),
            Scale::from(1.0),
        );
        let area = match extent {
            Extent::Everything => None,
            Extent::Changes(meshes) => {
                let changed = changed.into_iter().chain(meshes);
                let blurs: Vec<&Blur> = painted.blurs.iter().chain(elements.blurs()).collect();
                let area = redrawn_area(changed, &blurs, full);
                if area.is_none() {
                    return self.move_cursor(size, cursor_drawn);
                }
                area
            }
        };
        // Where this frame draws, and where the screen changes: all of it,
        // or the area the surfaces and the blurs they reach changed.
        let clip = area.unwrap_or(full);
        elements.hide_covered(&mut painted, full);
        self.share_layers(&gl, &mut painted, (screen_px, clip))?;
        // The scene is bound only once this frame is known to draw: on
        // llvmpipe binding it cost a cursor-only frame some 7 ms, five
        // times what the rest of it took.
        let (renderer, mut framebuffer) = match (&mut self.backend, &mut self.last_frame.scene) {
            (backend, Some(scene)) if offscreen => {
                let renderer = backend.renderer();
                let framebuffer = renderer.bind(scene)?;
                (renderer, framebuffer)
            }
            (Backend::Winit(backend), _) => backend.bind()?,
            #[cfg(feature = "kms")]
            (Backend::Kms(_), _) => unreachable!("the bare seat always draws offscreen"),
        };

        let mut frame = renderer.render(&mut framebuffer, size, Transform::Flipped180)?;
        let mut stage = Stage::new(&gl, &mut frame, screen_px, area, &mut self.graphics)?;
        frame.clear(Color32F::new(0.06, 0.09, 0.16, 1.0), &[clip])?;
        stage.lap(&mut frame, "clear")?;
        stage.below_windows(&mut frame, &mut painted.background, &elements)?;
        stage.windows(
            &mut frame,
            &painted.placements,
            painted.decorations,
            &elements,
        )?;
        // The windows as they are now, before the chrome's blur and panels
        // cover them.
        stage.copy_windows(&mut frame)?;
        stage.above_windows(&mut frame, &painted.blurs, &mut painted.chrome, &elements)?;
        // Locked: the session is drawn as usual, then covered.
        let locked = self.lock.locked;
        if locked {
            frame.clear(Color32F::new(0.06, 0.09, 0.16, 1.0), &[clip])?;
            stage.surfaces(&mut frame, &elements.lock)?;
            painted.enhanced_assistance_overlay.0.clear();
        }
        let wants_clean = self.agent.captures.iter().any(|c| c.exclude_overlay);
        let wants_full = self.agent.captures.iter().any(|c| !c.exclude_overlay);
        let wanted = wants_clean || self.screen_capture.wants(false, |id| alone.contains(&id));
        let bare = stage.capture(&mut frame, &mut self.screen_capture, &blits, false, wanted)?;
        // Paint the topmost Enhanced Assistance GPUI overlay and agent cursor after
        // clean capture readback so agent screenshots never see their own
        // annotations or cursor.
        stage.paint(&mut frame, &mut painted.enhanced_assistance_overlay)?;
        if matches!(cursor_drawn, cursor::Drawn::Painted) {
            stage.paint(&mut frame, &mut painted.cursor)?;
        }
        stage.forget_pictures(&mut frame)?;
        // What the cursor is drawn from is held with the frame's other client
        // buffers below.
        let (cursor_elements, over) = if in_scene {
            draw_cursor(&mut frame, &cursor_drawn, (0, 0).into())?;
            (cursor_drawn.into_elements(), None)
        } else {
            (Vec::new(), Some(cursor_drawn))
        };
        let wanted = wants_full || self.screen_capture.wants(true, |id| alone.contains(&id));
        let with_cursor =
            stage.capture(&mut frame, &mut self.screen_capture, &blits, true, wanted)?;
        // Not waited on: offscreen, the copy to the screen reads this frame
        // on the same context after it, and the fence that copy ends with
        // covers both.
        let _sync = frame.finish()?;
        stage.end(renderer, clip)?;
        if locked {
            self.lock.drawn();
        }
        drop(framebuffer);
        let drew_alone =
            Captures::draw_windows_alone(self, &gl, &painted.placements, &elements.windows, &alone);
        // The GPU may still be reading the client buffers; they stay held
        // until the frame is on screen (see `Kms::in_flight`). Before the
        // copy to the screen, so a frame that then fails to reach it does
        // not release them early either.
        #[cfg(feature = "kms")]
        if let Backend::Kms(k) = &mut self.backend {
            elements.hold(&mut k.in_flight, cursor_elements);
        }
        #[cfg(not(feature = "kms"))]
        drop(cursor_elements);
        if bare.is_some() || with_cursor.is_some() || !blits.is_empty() || drew_alone {
            Captures::deliver(self, bare.as_ref(), with_cursor.as_ref());
        }
        let captures = FrameCaptures {
            full: with_cursor.filter(|_| wants_full),
            clean: bare.filter(|_| wants_clean),
        };
        self.show(size, over, area)?;
        Ok((captures, Scene::Drawn))
    }
}
