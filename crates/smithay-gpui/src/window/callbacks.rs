//! The callbacks GPUI registers on a window.

use std::cell::RefCell;

use gpui::{
    DispatchEventResult, Pixels, PlatformInput, RequestFrameOptions, Size, WindowControlArea,
};

/// One registered callback, taken out while it runs so that it may register
/// another or ask for a frame without hitting a borrowed cell.
pub(crate) struct Slot<F: ?Sized>(RefCell<Option<Box<F>>>);

impl<F: ?Sized> Default for Slot<F> {
    fn default() -> Self {
        Self(RefCell::new(None))
    }
}

impl<F: ?Sized> Slot<F> {
    pub(crate) fn set(&self, callback: Box<F>) {
        *self.0.borrow_mut() = Some(callback);
    }

    /// Runs `call` on the callback, if one is set, and puts it back unless the
    /// call replaced it.
    pub(crate) fn with<R>(&self, call: impl FnOnce(&mut F) -> R) -> Option<R> {
        let mut callback = self.0.borrow_mut().take()?;
        let result = call(&mut callback);
        let mut slot = self.0.borrow_mut();
        if slot.is_none() {
            *slot = Some(callback);
        }
        Some(result)
    }

    pub(crate) fn take(&self) -> Option<Box<F>> {
        self.0.borrow_mut().take()
    }
}

/// Everything GPUI hooks into a window.
#[derive(Default)]
pub(crate) struct Callbacks {
    pub(crate) request_frame: Slot<dyn FnMut(RequestFrameOptions)>,
    pub(crate) input: Slot<dyn FnMut(PlatformInput) -> DispatchEventResult>,
    pub(crate) active: Slot<dyn FnMut(bool)>,
    pub(crate) hover: Slot<dyn FnMut(bool)>,
    pub(crate) resize: Slot<dyn FnMut(Size<Pixels>, f32)>,
    pub(crate) should_close: Slot<dyn FnMut() -> bool>,
    pub(crate) hit_test: Slot<dyn FnMut() -> Option<WindowControlArea>>,
    pub(crate) close: Slot<dyn FnOnce()>,
}
