//! Telling the compositor what is in a window.

use gpui::accesskit::TreeUpdate;

use super::WindowState;
use crate::Event;

impl WindowState {
    /// Passes on what is in the window. GPUI says it with every frame, the
    /// compositor hears it when it changed.
    pub(super) fn describe(&self, tree: TreeUpdate) {
        let mut described = self.described.borrow_mut();
        if described.as_ref() != Some(&tree) {
            *described = Some(tree.clone());
            let window = self.id;
            self.link.emit(Event::Access { window, tree });
        }
    }
}
