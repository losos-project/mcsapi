//! What a [`ButtonLike`] reports to assistive technology.

use super::ButtonLike;
use crate::prelude::*;
use gpui::Role;

impl ButtonLike {
    /// Sets the label announced by assistive technology for this button.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Sets the keyboard shortcut announced by assistive technology for this
    /// button. Use a human-friendly display string (the accelerator shown to
    /// sighted users), e.g. `"Ctrl-S"` - see
    /// [`KeyBinding::keyboard_shortcut_text`](crate::KeyBinding::keyboard_shortcut_text).
    /// [`Button`](crate::Button) sets this automatically from its displayed
    /// keybinding.
    #[must_use]
    pub fn aria_keyshortcuts(mut self, keyshortcuts: impl Into<SharedString>) -> Self {
        self.aria_keyshortcuts = Some(keyshortcuts.into());
        self
    }

    /// Sets the supplementary description announced by assistive technology
    /// after the button's name, role, and value.
    #[must_use]
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.aria_description = Some(description.into());
        self
    }

    /// Sets the current value reported to assistive technology. Use this when
    /// the button represents a control with a value, such as a combobox
    /// trigger whose value is the current selection.
    #[must_use]
    pub fn aria_value(mut self, value: impl Into<SharedString>) -> Self {
        self.aria_value = Some(value.into());
        self
    }

    /// Overrides the role reported to assistive technology.
    /// Defaults to [`Role::Button`].
    #[must_use]
    pub fn aria_role(mut self, role: Role) -> Self {
        self.aria_role = Some(role);
        self
    }

    /// Sets the expanded state reported to assistive technology, for buttons
    /// that control a popup (e.g. dropdown or disclosure triggers).
    #[must_use]
    pub fn aria_expanded(mut self, expanded: bool) -> Self {
        self.aria_expanded = Some(expanded);
        self
    }

    /// Registers a handler for an accessibility action (e.g.
    /// [`accesskit::Action::Expand`]) dispatched by assistive technology to
    /// this button. Also advertises the action to assistive technology.
    #[must_use]
    pub fn on_a11y_action(
        mut self,
        action: gpui::accesskit::Action,
        listener: impl FnMut(Option<&gpui::accesskit::ActionData>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.a11y_actions.push((action, Box::new(listener)));
        self
    }
}
