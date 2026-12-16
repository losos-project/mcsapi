//! The windows that are open, by id.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use crate::WindowId;
use crate::window::WindowState;

/// Open windows. GPUI owns them; this only finds them for the compositor's
/// requests, and forgets the ones GPUI has dropped.
#[derive(Default)]
pub(crate) struct Windows(RefCell<HashMap<WindowId, Weak<WindowState>>>);

impl Windows {
    pub(crate) fn insert(&self, id: WindowId, window: &Rc<WindowState>) {
        self.0.borrow_mut().insert(id, Rc::downgrade(window));
    }

    pub(crate) fn get(&self, id: WindowId) -> Option<Rc<WindowState>> {
        self.0.borrow().get(&id).and_then(Weak::upgrade)
    }

    /// Every window still open.
    pub(crate) fn all(&self) -> Vec<Rc<WindowState>> {
        let mut windows = self.0.borrow_mut();
        windows.retain(|_, window| window.strong_count() > 0);
        windows.values().filter_map(Weak::upgrade).collect()
    }
}
