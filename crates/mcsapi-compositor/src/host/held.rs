//! The client buffers a frame drew, kept from their clients while the GPU
//! may still read them.

use smithay::backend::renderer::element::Element;

/// What a frame drew from clients. Dropping it gives their buffers back.
#[derive(Default)]
pub(crate) struct Held(Vec<Box<dyn Element>>);

impl Held {
    /// Holds `elements` too.
    pub(crate) fn hold<E: Element + 'static>(&mut self, elements: impl IntoIterator<Item = E>) {
        let boxed = |e| Box::new(e) as Box<dyn Element>;
        self.0.extend(elements.into_iter().map(boxed));
    }

    /// Holds what `other` held too.
    pub(crate) fn take_over(&mut self, other: Self) {
        self.0.extend(other.0);
    }
}
