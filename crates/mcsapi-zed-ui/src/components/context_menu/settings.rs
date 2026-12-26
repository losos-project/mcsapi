//! The setters for how a menu looks and behaves.

use super::{AfterConfirm, ContextMenu};
use crate::{ListItemSpacing, prelude::*};
use gpui::{Action, FocusHandle, Subscription};

impl ContextMenu {
    #[must_use]
    pub fn context(mut self, focus: FocusHandle) -> Self {
        self.action_context = Some(focus);
        self
    }

    #[must_use]
    pub fn keep_open_on_confirm(mut self, keep_open: bool) -> Self {
        self.after_confirm = if keep_open {
            AfterConfirm::StayOpen
        } else {
            AfterConfirm::Close
        };
        self
    }

    #[must_use]
    pub fn fixed_width(mut self, width: DefiniteLength) -> Self {
        self.fixed_width = Some(width);
        self
    }

    #[must_use]
    pub fn spacing(mut self, spacing: ListItemSpacing) -> Self {
        self.spacing = spacing;
        self
    }

    #[must_use]
    pub fn end_slot_action(mut self, action: Box<dyn Action>) -> Self {
        self.end_slot_action = Some(action);
        self
    }

    #[must_use]
    pub fn key_context(mut self, context: impl Into<SharedString>) -> Self {
        self.key_context = context.into();
        self
    }

    #[must_use]
    pub fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    #[must_use]
    pub fn on_blur_subscription(self, new_subscription: Subscription) -> Self {
        Self {
            _on_blur_subscription: new_subscription,
            ..self
        }
    }
}
