//! What GPUI holds of a window.

use std::rc::Rc;

use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};

use super::WindowState;
use crate::Event;

/// The handle GPUI keeps for a window; dropping it closes the window.
pub(crate) struct OffscreenWindow(pub(crate) Rc<WindowState>);

impl Drop for OffscreenWindow {
    fn drop(&mut self) {
        self.0.link.emit(Event::Closed(self.0.id));
    }
}

impl HasWindowHandle for OffscreenWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        Err(HandleError::NotSupported)
    }
}

impl HasDisplayHandle for OffscreenWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Err(HandleError::NotSupported)
    }
}
