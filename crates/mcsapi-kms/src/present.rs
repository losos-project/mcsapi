//! Copying the frame drawn offscreen onto the displays.

use smithay::{
    backend::renderer::gles::GlesTexture,
    desktop::utils::OutputPresentationFeedback,
    utils::{Physical, Rectangle, Transform},
};
use tracing::warn;

use super::{Kms, Result, displays::Queued, part::Turn};
use mcsapi_scene::{cursor::Drawn, held::Held};

/// What of the scene changed since it was some frames younger.
pub type Damage<'a> = &'a dyn Fn(usize) -> Vec<Rectangle<i32, Physical>>;

impl Kms {
    /// Copies each display's part of `scene`, the frame drawn offscreen, to
    /// it, turned by `transform`, with the feedback for when the main one
    /// shows it. `damage` says where a buffer needs it.
    /// # Errors
    /// When the main display fails; the others are let be.
    pub fn present(
        &mut self,
        scene: &GlesTexture,
        transform: Transform,
        feedback: Option<OutputPresentationFeedback>,
        cursor: Option<Drawn>,
        damage: Damage<'_>,
    ) -> Result {
        let mut feedback = feedback;
        self.frames += 1;
        let frame = self.frames;
        for (i, display) in self.displays.iter_mut().enumerate() {
            let main = i == 0;
            // The main display takes every frame, as its vblanks time them.
            match display.turn(frame, damage) {
                Turn::Full if !main => {
                    display.behind = true;
                    continue;
                }
                Turn::Same if !main => continue,
                _ => {}
            }
            let copied = display.copy(
                &mut self.renderer,
                scene,
                transform,
                cursor.as_ref(),
                frame,
                damage,
            );
            match copied {
                // Only the main display holds the clients' buffers (see
                // `in_flight`), and a cursor's with them.
                Ok(()) => display.queued.push_back(if main {
                    Queued {
                        elements: std::mem::take(&mut self.in_flight),
                        feedback: feedback.take(),
                    }
                } else {
                    Queued {
                        elements: Held::default(),
                        feedback: None,
                    }
                }),
                Err(e) if main => return Err(e),
                Err(e) => {
                    display.shown.clear();
                    let connector = &display.name;
                    warn!(connector, error = %e, "cannot show the frame");
                }
            }
        }
        // Let go of with the frame that drew it.
        let main = self.displays.first_mut();
        if let (Some(cursor), Some(queued)) = (cursor, main.and_then(|d| d.queued.back_mut())) {
            queued.elements.hold(cursor.into_elements());
        }
        Ok(())
    }
}
