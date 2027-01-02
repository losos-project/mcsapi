//! How drawing is shared between the processor and the graphics card.
//!
//! Each has work that it does best: text and widgets, and windows and blurs.
//! [`Shares`] gives the layers that either can draw to the one that was less
//! busy lately, so that both take about the same time.

use std::time::Duration;

use mcsapi_nearest::Nearest as _;

/// How busy the processor and the card were with the frames so far.
#[derive(Clone, Copy, Debug)]
pub struct Shares {
    /// Seconds, of which each later frame leaves a little less.
    processor: f64,
    card: f64,
    /// The layers the processor drew lately, in pixels, and the seconds they
    /// took it with the way to the card.
    layers: (f64, f64),
}

impl Default for Shares {
    fn default() -> Self {
        Self {
            processor: 0.0,
            card: 0.0,
            layers: (1e6, 4e-3),
        }
    }
}

impl Shares {
    /// A frame was drawn: what it took the processor, and what the card said
    /// of earlier ones since. About the last hundred frames count.
    pub fn drew(&mut self, processor: Duration, card: Duration) {
        let keep = 0.99;
        self.processor = self.processor.mul_add(keep, processor.as_secs_f64());
        self.card = self.card.mul_add(keep, card.as_secs_f64());
    }

    /// The processor drew `pixels` of layers in `took`.
    pub fn layers_took(&mut self, pixels: u64, took: Duration) {
        if pixels > 0 {
            let (drawn, seconds) = self.layers;
            let pixels: f64 = pixels.nearest();
            let keep = 0.9;
            self.layers = (
                drawn.mul_add(keep, pixels),
                seconds.mul_add(keep, took.as_secs_f64()),
            );
        }
    }

    /// How much of each of the layers, given by their pixels, the processor
    /// is to draw this time. It takes the smallest first and a part of the
    /// last, until it would have been as busy as the card, and never for
    /// longer than `spare`.
    #[must_use]
    pub fn for_processor(&self, layers: &[u64], spare: Duration) -> Vec<u64> {
        let mut smallest: Vec<usize> = (0..layers.len()).collect();
        smallest.sort_by_key(|layer| layers[*layer]);
        let (drawn, seconds) = self.layers;
        let pixel = seconds / drawn.max(1.0);
        let free = (self.card - self.processor).min(spare.as_secs_f64());
        let mut left: u64 = (free.max(0.0) / pixel).nearest();
        let mut taken = vec![0; layers.len()];
        for layer in smallest {
            taken[layer] = left.min(layers[layer]);
            left -= taken[layer];
        }
        taken
    }

    /// The processor's part of the time, from 0 to 1, once there is any.
    #[must_use]
    pub fn processor(&self) -> Option<f64> {
        let both = self.processor + self.card;
        (both > 0.0).then_some(self.processor / both)
    }
}

#[cfg(test)]
mod tests;
