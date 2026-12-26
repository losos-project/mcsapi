mod preview;
mod render;

use crate::handlers::{
    ClickHandler, HoverHandler, MouseDownHandler, SharedClickHandler, TooltipBuilder,
};
use std::sync::Arc;

use gpui::{AnyView, ClickEvent, MouseDownEvent};

use crate::prelude::*;

#[derive(IntoElement, RegisterComponent)]
pub struct TreeViewItem {
    id: ElementId,
    group_name: Option<SharedString>,
    label: SharedString,
    state: ItemState,
    expansion: Expansion,
    root_item: bool,
    tooltip: Option<TooltipBuilder>,
    on_click: Option<ClickHandler>,
    on_hover: Option<HoverHandler>,
    on_toggle: Option<SharedClickHandler>,
    on_secondary_mouse_down: Option<MouseDownHandler>,
    tab_index: Option<isize>,
    focus_handle: Option<gpui::FocusHandle>,
}

#[derive(Default)]
struct ItemState {
    selected: bool,
    disabled: bool,
    focused: bool,
}

/// Whether the children of an item show.
#[derive(Default)]
struct Expansion {
    expanded: bool,
    default_expanded: bool,
}

impl TreeViewItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            group_name: None,
            label: label.into(),
            state: ItemState::default(),
            expansion: Expansion::default(),
            root_item: false,
            tooltip: None,
            on_click: None,
            on_hover: None,
            on_toggle: None,
            on_secondary_mouse_down: None,
            tab_index: None,
            focus_handle: None,
        }
    }

    #[must_use]
    pub fn group_name(mut self, group_name: impl Into<SharedString>) -> Self {
        self.group_name = Some(group_name.into());
        self
    }

    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    #[must_use]
    pub fn on_hover(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Box::new(handler));
        self
    }

    #[must_use]
    pub fn on_secondary_mouse_down(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_secondary_mouse_down = Some(Box::new(handler));
        self
    }

    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Fn(&mut Window, &mut App) -> AnyView + 'static) -> Self {
        self.tooltip = Some(Box::new(tooltip));
        self
    }

    #[must_use]
    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.tab_index = Some(tab_index);
        self
    }

    #[must_use]
    pub fn expanded(mut self, toggle: bool) -> Self {
        self.expansion.expanded = toggle;
        self
    }

    #[must_use]
    pub fn default_expanded(mut self, default_expanded: bool) -> Self {
        self.expansion.default_expanded = default_expanded;
        self
    }

    #[must_use]
    pub fn on_toggle(
        mut self,
        on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Arc::new(on_toggle));
        self
    }

    #[must_use]
    pub fn root_item(mut self, root_item: bool) -> Self {
        self.root_item = root_item;
        self
    }

    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    #[must_use]
    pub fn track_focus(mut self, focus_handle: &gpui::FocusHandle) -> Self {
        self.focus_handle = Some(focus_handle.clone());
        self
    }
}

impl Disableable for TreeViewItem {
    fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }
}

impl Toggleable for TreeViewItem {
    fn toggle_state(mut self, selected: bool) -> Self {
        self.state.selected = selected;
        self
    }
}
