//! What the shell paints for a frame, before anything is drawn.

use mcsapi_canvas::{Color32, Input as Told, Order, Painter, Rect};
use smithay::utils::{Physical, Size};

use super::Host;
use mcsapi_scene::pass::{Fingerprint, Pass};
use mcsapi_shell::{Blur, Placement, Shell, WindowPictures, enhanced_assistance::Arrow};

/// What the canvases painted for a frame, and where windows and blurs go.
pub(super) struct Painted {
    pub(super) placements: Vec<Placement>,
    pub(super) blurs: Vec<Blur>,
    pub(super) background: Pass,
    /// One per placement.
    pub(super) decorations: Vec<Pass>,
    pub(super) chrome: Pass,
    pub(super) enhanced_assistance_overlay: Pass,
    pub(super) cursor: Pass,
}

impl Painted {
    /// What the scene is drawn from, but for what clients show.
    pub(super) fn fingerprint(&self, size: Size<i32, Physical>, locked: bool) -> Fingerprint {
        Fingerprint::of(
            (size, locked),
            &self.placements,
            &self.blurs,
            [
                &self.background,
                &self.chrome,
                &self.enhanced_assistance_overlay,
            ]
            .into_iter()
            .chain(&self.decorations),
        )
    }
}

impl<S: Shell> Host<S> {
    /// Has the shell paint each layer of a frame.
    pub(super) fn paint_frame(&mut self, screen: Rect) -> Painted {
        let elapsed = self.now_ms();
        let time = self.start.elapsed().as_secs_f64();

        let pointer = self.canvas_pos();
        self.show_pictures(screen);
        let chrome = self.paint_chrome(screen, elapsed, time);
        let enhanced_assistance_overlay = self.paint_enhanced_assistance(screen, time);
        // Its own pass, so it stays above overlays drawn after the chrome.
        let cursor_pos = self.shown_cursor_pos(pointer);
        let cursor = self.paint_only(screen, time, |_, painter| {
            let arrow = Arrow {
                tip: cursor_pos,
                fill: Color32::BLACK,
            };
            arrow.paint(painter);
        });
        let blurs = self.shell.blur_regions();
        let placements = self.shell.placements();
        let background = self.paint_only(screen, time, |shell, painter| {
            shell.paint_background(painter, screen);
        });
        let mut decorations = Vec::with_capacity(placements.len());
        for p in &placements {
            decorations.push(self.paint_only(screen, time, |shell, painter| {
                shell.paint_decoration(painter, p);
            }));
        }
        Painted {
            placements,
            blurs,
            background,
            decorations,
            chrome,
            enhanced_assistance_overlay,
            cursor,
        }
    }

    /// Hands the shell the pictures its chrome may paint.
    fn show_pictures(&mut self, screen: Rect) {
        // The texture is filled by draw() later, after the windows and
        // before the chrome, so the chrome built now shows this frame's.
        self.graphics.wants_pictures = self.shell.wants_window_pictures();
        let pictures = self
            .graphics
            .pictures
            .as_ref()
            .filter(|_| self.graphics.wants_pictures)
            .map(|p| WindowPictures {
                texture: p.id,
                size: screen.size(),
            });
        self.shell.window_pictures(pictures);
        #[cfg(feature = "gpui")]
        if let Some(layer) = &self.gpui {
            self.shell.gpui_pictures(&layer.pictures());
        }
        #[cfg(feature = "gpui")]
        if let Some(layer) = &self.enhanced_assistance.overlay {
            self.shell
                .enhanced_assistance_overlay_pictures(&layer.pictures());
        }
    }

    /// The shell's chrome, given what happened to it since the last frame.
    fn paint_chrome(&mut self, screen: Rect, elapsed: u32, time: f64) -> Pass {
        let input = Told {
            screen,
            events: std::mem::take(&mut self.chrome_events),
            time,
            ..Told::default()
        };
        let shell = &mut self.shell;
        let mut drawn = (self.chrome).run(input, |canvas| shell.chrome(canvas, elapsed));
        self.graphics.textures.append(&mut drawn.textures);
        #[cfg(feature = "gpui")]
        self.chrome_copies();
        #[cfg(feature = "gpui")]
        if let Some(layer) = &mut self.gpui {
            layer.find(&drawn.shapes);
        }
        self.access.chrome = Some(drawn.access.clone());
        Pass::from(drawn)
    }

    /// One layer the shell only paints, which nothing can happen to.
    pub(super) fn paint_only(
        &mut self,
        screen: Rect,
        time: f64,
        paint: impl FnOnce(&mut S, &Painter),
    ) -> Pass {
        let input = Told {
            screen,
            time,
            ..Told::default()
        };
        let shell = &mut self.shell;
        let mut drawn = self.decorations.run(input, |canvas| {
            paint(shell, &canvas.painter(Order::Background));
        });
        self.graphics.textures.append(&mut drawn.textures);
        drawn.into()
    }
}
