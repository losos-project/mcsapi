//! What a [`ListItem`] reports to assistive technology.

use gpui::Role;

use super::ListItem;
use crate::prelude::*;

/// The accessible properties of an item. Without a `role` most of them are not reported.
#[derive(Default)]
pub(super) struct AriaProperties {
    pub(super) role: Option<Role>,
    pub(super) label: Option<SharedString>,
    pub(super) keyshortcuts: Option<SharedString>,
    pub(super) checked: Option<bool>,
    pub(super) active_descendant: bool,
}

impl ListItem {
    /// Sets the accessible role reported to assistive technology (e.g.
    /// [`Role::MenuItem`] when this item is part of a menu). When unset, the
    /// item is not reported as a distinct node, matching list defaults.
    #[must_use]
    pub fn aria_role(mut self, role: Role) -> Self {
        self.aria.role = Some(role);
        self
    }

    /// Sets the label announced by assistive technology. List items render
    /// arbitrary children, so this should be set when a meaningful textual
    /// label exists.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria.label = Some(label.into());
        self
    }

    /// Sets the keyboard shortcut announced by assistive technology for this
    /// item, e.g. a menu item's accelerator. Requires [`Self::aria_role`] to be
    /// set. Use a human-friendly display string (the accelerator shown to
    /// sighted users), e.g. `"Ctrl-S"`.
    #[must_use]
    pub fn aria_keyshortcuts(mut self, keyshortcuts: impl Into<SharedString>) -> Self {
        self.aria.keyshortcuts = Some(keyshortcuts.into());
        self
    }

    /// Sets the checked state reported to assistive technology, independent of
    /// the visual disclosure [`Self::toggle`]. Use this for checkable items
    /// such as a [`Role::MenuItemCheckBox`] entry so screen readers announce
    /// "checked"/"not checked" accurately.
    #[must_use]
    pub fn aria_checked(mut self, checked: bool) -> Self {
        self.aria.checked = Some(checked);
        self
    }

    /// Reports this item as the accessibility focus, overriding the element
    /// that holds real keyboard focus. Requires [`Self::aria_role`] to be set.
    ///
    /// Use this on the selected item of a composite widget (e.g. a menu) that
    /// keeps keyboard focus on its container. It is honored only while the
    /// container actually holds focus, so it is safe to set unconditionally on
    /// the selected item. See [`StatefulInteractiveElement::aria_active_descendant`].
    #[must_use]
    pub fn aria_active_descendant(mut self) -> Self {
        self.aria.active_descendant = true;
        self
    }
}
