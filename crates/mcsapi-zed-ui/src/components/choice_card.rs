mod preview;
mod render;

use crate::prelude::*;
use gpui::ClickEvent;

enum ChoiceCardKind {
    Radio,
    Checkbox,
}

/// A full-width, clickable card representing a single choice, with a leading radio or checkbox
/// indicator, a label, and an optional description.
///
/// The card owns its focus, click handling, and accessibility semantics. Place related cards in
/// a container with the `RadioGroup` (for radio cards) or `Group` role so assistive technology
/// announces them together.
#[derive(IntoElement, RegisterComponent)]
pub struct ChoiceCard {
    id: ElementId,
    kind: ChoiceCardKind,
    label: SharedString,
    description: Option<SharedString>,
    is_selected: bool,
    invalid: bool,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl ChoiceCard {
    /// A card for one of several mutually exclusive choices, with a radio indicator.
    /// Place sibling cards in a `Role::RadioGroup` container.
    pub fn radio(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        is_selected: bool,
    ) -> Self {
        Self::new(id, ChoiceCardKind::Radio, label, is_selected)
    }

    /// A card for an independently toggled choice, with a checkbox indicator.
    /// Place sibling cards in a `Role::Group` container.
    pub fn checkbox(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        is_selected: bool,
    ) -> Self {
        Self::new(id, ChoiceCardKind::Checkbox, label, is_selected)
    }

    fn new(
        id: impl Into<ElementId>,
        kind: ChoiceCardKind,
        label: impl Into<SharedString>,
        is_selected: bool,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            label: label.into(),
            description: None,
            is_selected,
            invalid: false,
            on_click: None,
        }
    }

    /// Secondary text shown below the label and announced by assistive technology.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Draws the card border, and the radio indicator if any, in the error color.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// The card is only focusable and shows a pointer cursor once a click handler is set.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}
