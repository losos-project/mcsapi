//! What the processor and the card each took, for the log.

use std::time::{Duration, Instant};

use mcsapi_scene::{Renderer, helper::Drawn};
use tracing::{debug, info};

use crate::frames::WINDOW;

/// The time both took for the frames since the last line in the log.
#[derive(Debug, Default)]
pub(super) struct Halves {
    window: Sum,
    hour: Sum,
}

#[derive(Debug, Default)]
struct Sum {
    since: Option<Instant>,
    processor: Duration,
    card: Duration,
    frames: u32,
    /// What the processor drew of what the card could have drawn too.
    layers: usize,
}

impl Halves {
    /// The processor drew these layers for the frame being drawn.
    pub(super) fn layers(&mut self, drawn: &Drawn) {
        for sum in [&mut self.window, &mut self.hour] {
            sum.layers += drawn.layers();
        }
    }

    /// A frame took this long. Says so every few seconds to who debugs
    /// frames, and every hour to everybody.
    pub(super) fn drew(&mut self, processor: Duration, card: Duration, by: Renderer) {
        if let Some(said) = self.window.add(processor, card, WINDOW) {
            debug!(target: "mcsapi_compositor::frames", ?by, "{said}");
        }
        if let Some(said) = self.hour.add(processor, card, Duration::from_hours(1)) {
            info!(?by, "{said}");
        }
    }
}

impl Sum {
    /// Adds a frame, and says what there was once `window` is over.
    fn add(&mut self, processor: Duration, card: Duration, window: Duration) -> Option<String> {
        let since = *self.since.get_or_insert_with(Instant::now);
        self.processor += processor;
        self.card += card;
        self.frames += 1;
        (since.elapsed() >= window).then(|| std::mem::take(self).said())
    }

    fn said(&self) -> String {
        let both = (self.processor + self.card).max(Duration::from_nanos(1));
        let percent = self.processor.as_secs_f64() / both.as_secs_f64() * 100.0;
        let [processor, card] = [self.processor, self.card]
            .map(|took| took.as_secs_f64() * 1e3 / f64::from(self.frames.max(1)));
        format!(
            "who drew: processor {percent:.0} %, card {:.0} %; {processor:.2} ms and {card:.2} ms \
             a frame, {} frames, {} layers by the processor",
            100.0 - percent,
            self.frames,
            self.layers,
        )
    }
}

#[cfg(test)]
mod tests;
