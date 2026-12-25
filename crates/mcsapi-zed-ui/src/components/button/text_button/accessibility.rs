//! What a [`Button`] reports to assistive technology.

use super::Button;
use crate::prelude::*;

impl Button {
    /// Sets the label announced by assistive technology.
    /// Defaults to the button's visible label.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.base = self.base.aria_label(label);
        self
    }

    /// Sets the supplementary description announced by assistive technology
    /// after the button's name, role, and value.
    #[must_use]
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.base = self.base.aria_description(description);
        self
    }

    /// Sets the current value reported to assistive technology. Use this when
    /// the button represents a control with a value, such as a combobox
    /// trigger whose value is the current selection.
    #[must_use]
    pub fn aria_value(mut self, value: impl Into<SharedString>) -> Self {
        self.base = self.base.aria_value(value);
        self
    }

    /// Overrides the role reported to assistive technology.
    /// Defaults to [`gpui::Role::Button`].
    #[must_use]
    pub fn aria_role(mut self, role: gpui::Role) -> Self {
        self.base = self.base.aria_role(role);
        self
    }

    /// Sets the expanded state reported to assistive technology, for buttons
    /// that control a popup (e.g. dropdown or disclosure triggers).
    #[must_use]
    pub fn aria_expanded(mut self, expanded: bool) -> Self {
        self.base = self.base.aria_expanded(expanded);
        self
    }

    /// Registers a handler for an accessibility action (e.g.
    /// [`gpui::accesskit::Action::Expand`]) dispatched by assistive technology.
    #[must_use]
    pub fn on_a11y_action(
        mut self,
        action: gpui::accesskit::Action,
        listener: impl FnMut(Option<&gpui::accesskit::ActionData>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self.base.on_a11y_action(action, listener);
        self
    }
}
