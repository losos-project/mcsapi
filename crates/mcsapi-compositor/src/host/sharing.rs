//! Sharing the drawing of a frame between the processor and the card, by
//! what each took for the frames before (see [`mcsapi_scene::shares`]).

use std::time::Duration;

use mcsapi_gl::{Current, Gl, Timer};
use mcsapi_scene::{Renderer, helper::Helper, pass::Pass, shares::Shares};
use mcsapi_shell::Shell;
use smithay::utils::{Physical, Rectangle};
use tracing::{info, warn};

use super::{Host, Result, painted::Painted};

mod clock;
mod halves;

pub(super) use clock::Clock;
use halves::Halves;

/// Who draws what, and how long both took.
#[derive(Default)]
pub(super) struct Sharing {
    helper: Option<Helper>,
    timer: Option<Timer>,
    /// Whether both were looked for.
    opened: bool,
    shares: Shares,
    halves: Halves,
    /// What the processor took since the last frame on other threads: for
    /// GPUI's windows, and for layers that Mesa draws on several.
    elsewhere: Duration,
}

impl Sharing {
    /// The processor `took` this long on another thread.
    #[cfg(feature = "gpui")]
    pub(super) fn add(&mut self, took: Duration) {
        self.elsewhere += took;
    }

    /// Looks for what it needs, once: the card's clock unless the processor
    /// draws everything, and the processor beside a card that draws.
    fn open(&mut self, gl: &Current<'_>, rendering: Renderer) {
        if std::mem::replace(&mut self.opened, true) || rendering == Renderer::Software {
            return;
        }
        self.timer = Timer::new(gl)
            .inspect_err(|e| info!(reason = %e, "the card's time is not known"))
            .ok();
        // Without the card's time there is nothing to share by.
        if rendering == Renderer::Both && self.timer.is_some() {
            self.helper = Helper::open()
                .inspect_err(|e| warn!(error = %e, "the card draws every layer"))
                .ok();
        }
    }
}

impl<S: Shell> Host<S> {
    /// Starts the card's clock for a frame, or stops it.
    pub(super) fn time_card(&mut self, running: bool) -> Result {
        let (gl, rendering) = (self.gl()?, self.backend.rendering());
        let gl = gl.outside_frame(self.backend.renderer())?;
        let sharing = &mut self.sharing;
        sharing.open(&gl, rendering);
        if let Some(timer) = &mut sharing.timer {
            if running {
                timer.start(&gl);
            } else {
                timer.stop(&gl);
            }
        }
        Ok(())
    }

    /// A frame begun with `clock` is drawn: notes what it took. To wait for
    /// the card is no work, but what Mesa draws on other threads is.
    pub(super) fn note_shares(&mut self, clock: &Clock) {
        let rendering = self.backend.rendering();
        let here = match rendering {
            Renderer::Software => clock.passed(),
            Renderer::Both | Renderer::Gpu => clock.worked(),
        };
        let processor = here + std::mem::take(&mut self.sharing.elsewhere);
        let card = self.card_told().unwrap_or_default();
        let sharing = &mut self.sharing;
        sharing.shares.drew(processor, card);
        sharing.halves.drew(processor, card, rendering);
    }

    /// What the card says of earlier frames.
    fn card_told(&mut self) -> Option<Duration> {
        let gl = self.graphics.gl.clone()?;
        let timer = self.sharing.timer.as_mut()?;
        let gl = gl.outside_frame(self.backend.renderer()).ok()?;
        Some(timer.told(&gl))
    }

    /// Has the processor draw its part of what was painted, within `clip`,
    /// and puts pictures of it in its place. Where that fails, the card
    /// draws every layer from then on.
    pub(super) fn share_layers(
        &mut self,
        gl: &Gl,
        layers: &mut Painted,
        (screen, clip): ([u32; 2], Rectangle<i32, Physical>),
    ) -> Result {
        // Half of the time there is for a frame is left to the rest of it.
        let spare = self.frame_interval() / 2;
        let sharing = &mut self.sharing;
        let Some(helper) = &mut sharing.helper else {
            return Ok(());
        };
        let mut passes = layers.layers();
        let clock = Clock::start();
        let drawn = helper.draw(&mut passes, (screen, clip), &sharing.shares, spare);
        sharing.elsewhere += clock.passed().saturating_sub(clock.worked());
        let gl = gl.outside_frame(self.backend.renderer())?;
        let shown = drawn.and_then(|drawn| {
            let (Some(drawn), Some(painter)) = (drawn, &mut self.graphics.painter) else {
                return Ok(());
            };
            sharing.halves.layers(&drawn);
            Ok(helper.show(&gl, painter, &drawn, &mut sharing.shares)?)
        });
        if let Err(e) = shown {
            warn!(error = %e, "the card draws every layer from now on");
            sharing.helper = None;
            return Err(e);
        }
        Ok(())
    }

    /// Brings the helper's pictures up to date.
    pub(super) fn update_helper(&mut self) {
        let (sharing, textures) = (&mut self.sharing, &self.graphics.textures);
        if let Some(helper) = &mut sharing.helper
            && let Err(e) = helper.update(textures)
        {
            warn!(error = %e, "the card draws every layer from now on");
            sharing.helper = None;
        }
    }
}

impl Painted {
    /// The layers that either can draw. A decoration on its way elsewhere is
    /// stretched as it is drawn, which is the card's.
    fn layers(&mut self) -> Vec<&mut Pass> {
        let still = self.placements.iter().map(|p| p.motion.is_none());
        let decorations = self.decorations.iter_mut().zip(still);
        std::iter::once(&mut self.background)
            .chain(decorations.filter_map(|(pass, still)| still.then_some(pass)))
            .chain([&mut self.chrome, &mut self.enhanced_assistance_overlay])
            .collect()
    }
}
