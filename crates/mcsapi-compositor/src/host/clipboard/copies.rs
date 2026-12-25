//! What is copied in the chrome itself, for the clipboard.

use std::sync::Arc;

use super::{Clip, Host};
use crate::host::gpui::Layer;
use mcsapi_shell::Shell;

impl Clip {
    /// Text, under the names Wayland and X11 apps ask for it by.
    fn text(text: String) -> Self {
        let bytes: Arc<[u8]> = text.into_bytes().into();
        Self {
            types: ["text/plain;charset=utf-8", "text/plain", "UTF8_STRING"]
                .into_iter()
                .map(|mime| (mime.to_owned(), Arc::clone(&bytes)))
                .collect(),
        }
    }
}

impl<S: Shell + 'static> Host<S> {
    /// The palette's and the overview's fields copy like an app's: serves
    /// what the chrome's GPUI app copied for this frame.
    pub(in crate::host) fn chrome_copies(&mut self) {
        if let Some(text) = self.gpui.as_mut().and_then(Layer::take_copied) {
            self.clipboard
                .serve(&self.display, &self.seat, Arc::new(Clip::text(text)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Clip;

    #[test]
    fn copied_text_is_offered_under_every_text_name() {
        let clip = Clip::text("héllo".into());
        assert!(clip.mime_types().contains(&"UTF8_STRING".to_owned()));
        assert_eq!(clip.as_text().as_deref(), Some("héllo"));
    }
}
