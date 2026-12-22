//! What is copied in the chrome itself, for the clipboard.

use super::Host;
use crate::{Shell, egui};

impl<S: Shell + 'static> Host<S> {
    /// The palette's and the overview's fields copy like an app's: serves
    /// what the chrome's egui or GPUI copied for this frame.
    pub(super) fn chrome_copies(&mut self, commands: Vec<egui::OutputCommand>) {
        for command in commands {
            if let egui::OutputCommand::CopyText(text) = command {
                self.set_clipboard_text(text);
            }
        }
        #[cfg(feature = "gpui")]
        if let Some(text) = self.gpui.as_mut().and_then(super::gpui::Layer::take_copied) {
            self.set_clipboard_text(text);
        }
    }
}
