//! One tick of the frame: whether it is drawn again, how much of it, and
//! what follows once it is.

use std::time::Duration;

use mcsapi_canvas::{Pos2, Rect, Vec2};
use mcsapi_nearest::Nearest as _;
use smithay::desktop::utils::send_frames_surface_tree;

use super::{
    Host,
    frame_timer::Tick,
    scene::{Extent, Scene},
    sharing::Clock,
};
use mcsapi_protocols::capture::CaptureHandler as _;
use mcsapi_scene::cursor;
use mcsapi_shell::Shell;

impl<S: Shell> Host<S> {
    /// Draws one frame: background, then per window its decoration and
    /// content, then the chrome and the pointer, when something on screen
    /// may have changed.
    pub(super) fn render(&mut self) -> Tick {
        // Nothing is drawn while output power has the display off.
        if !self.backend.can_draw() || !self.output_config.powered() {
            self.run_commands();
            return Tick::Busy;
        }
        self.update_refresh();
        self.shell.tick();
        self.run_commands();
        self.agent_step();
        self.sync();
        let Some(forced) = self.frame_wanted() else {
            // A commit timer still falls due, and a fifo barrier still
            // clears, with nothing to draw.
            self.release_barriers();
            return Tick::Idle;
        };
        self.redraw.dirty = false;
        self.redraw.moved = false;
        self.redraw.requested = false;
        #[cfg(feature = "kms")]
        self.copy_the_rest();
        let size = self.backend.size();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(size.w.nearest(), size.h.nearest()));
        let clock = Clock::start();
        let painted = self.paint_frame(screen);
        let on_client = self
            .seat
            .get_pointer()
            .is_some_and(|p| p.current_focus().is_some());
        let cursor_drawn = self.cursors.drawn(
            self.backend.renderer(),
            on_client,
            self.pointer,
            self.start.elapsed(),
        );

        let in_scene = self.cursor_in_scene(&cursor_drawn);
        // New pictures may be what meshes drawn before them show.
        let fingerprint = (!in_scene
            && self.graphics.textures.is_empty()
            && !self.graphics.wants_pictures
            && !self.screen_capture.wants(false, |id| self.has_window(id)))
        .then(|| painted.fingerprint(size, self.lock.locked));
        // Unless something else changed, the scene is drawn again only
        // where surfaces changed or the meshes differ from the scene
        // already drawn, and copied to the screen only there and where the
        // cursor moved.
        let extent = match (&fingerprint, &self.last_frame.fingerprint) {
            (Some(now), Some(before)) if !forced => now
                .changed_since(before)
                .map_or(Extent::Everything, Extent::Changes),
            _ => Extent::Everything,
        };
        self.take_presentation_feedback();
        let drawn = self
            .time_card(true)
            .and_then(|()| self.draw(size, painted, cursor_drawn, in_scene, extent));
        let drawn = self.time_card(false).and(drawn);
        self.note_shares(&clock);
        self.last_frame.fingerprint = fingerprint.filter(|_| drawn.is_ok());
        let outcome = drawn.as_ref().map_or(Scene::Drawn, |(_, outcome)| *outcome);
        if outcome == Scene::Unchanged {
            // The frame was built for a move or an animation, or a client committed
            // nothing new, and nothing on screen changed.
            self.release_barriers();
            self.send_frames();
            self.run_commands();
            return Tick::Idle;
        }
        self.frame_drawn(drawn.is_ok());
        // A frame that failed is tried again on the next tick.
        self.redraw.dirty |= drawn.is_err();
        self.answer_captures(
            drawn
                .map(|(captures, _)| captures)
                .map_err(|e| e.to_string()),
        );
        #[cfg(feature = "atspi")]
        if let Some(mut atspi) = self.access.atspi.take()
            && atspi.update(|| self.build_tree())
        {
            self.access.atspi = Some(atspi);
        }

        self.send_frames();
        self.run_commands();
        match outcome {
            Scene::Cursor => Tick::Cursor,
            _ => Tick::Drawn,
        }
    }

    /// Whether the cursor goes into the scene: where the scene is the screen
    /// (a window drawn into directly), where the canvas paints it (the screen
    /// is turned the other way up from it; see `kms.rs`), and where a capture
    /// wants it. Then the scene cannot be shown again with the cursor
    /// elsewhere.
    fn cursor_in_scene(&self, cursor: &cursor::Drawn) -> bool {
        !self.backend.offscreen()
            || matches!(cursor, cursor::Drawn::Painted)
            || !self.agent.captures.is_empty()
            || self.screen_capture.wants(true, |id| self.has_window(id))
    }

    /// Tells every surface on screen a frame was shown.
    fn send_frames(&mut self) {
        let now = self.start.elapsed();
        for window in self.space.elements() {
            window.send_frame(&self.output, now, Some(Duration::ZERO), |_, _| {
                Some(self.output.clone())
            });
        }
        self.waiting_send_frames(now);
        self.wlr_send_frames(now);
        self.lock.send_frames(&self.output, now);
        self.input_method.send_frames(&self.output, now);
        if let Some(surface) = self.cursors.surface() {
            send_frames_surface_tree(surface, &self.output, now, Some(Duration::ZERO), |_, _| {
                Some(self.output.clone())
            });
        }
    }
}
