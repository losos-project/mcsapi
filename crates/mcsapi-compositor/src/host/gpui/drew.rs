//! How long the app's windows took to draw.

use std::time::Duration;

use super::Layer;

impl Layer {
    /// How long since this was last asked.
    pub(in crate::host) fn take_drew(&mut self) -> Duration {
        std::mem::take(&mut self.drew)
    }
}
