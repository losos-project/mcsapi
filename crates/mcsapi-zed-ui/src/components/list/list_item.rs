mod aria;
mod builder;
mod preview;
mod render;
mod slots;

use crate::handlers::{
    ClickHandler, HoverHandler, MouseDownHandler, SharedClickHandler, TooltipBuilder,
};
use gpui::{AnyElement, Pixels, px};
use smallvec::SmallVec;

use aria::AriaProperties;

use crate::prelude::*;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy, Default)]
pub enum ListItemSpacing {
    #[default]
    Dense,
    ExtraDense,
    Sparse,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum DockSide {
    Left,
    Right,
}

#[derive(Default)]
enum EndSlotVisibility {
    #[default]
    Always,
    OnHover,
    SwapOnHover(AnyElement),
}

#[derive(IntoElement, RegisterComponent)]
pub struct ListItem {
    id: ElementId,
    group_name: Option<SharedString>,
    state: ItemState,
    shape: ItemShape,
    spacing: ListItemSpacing,
    indent_level: usize,
    indent_step_size: Pixels,
    /// A slot for content that appears before the children, like an icon or avatar.
    start_slot: Option<AnyElement>,
    /// A slot for content that appears after the children, usually on the other side of the header.
    /// This might be a button, a disclosure arrow, a face pile, etc.
    end_slot: Option<AnyElement>,
    end_slot_visibility: EndSlotVisibility,
    toggle: Option<bool>,
    on_click: Option<ClickHandler>,
    on_hover: Option<HoverHandler>,
    on_toggle: Option<SharedClickHandler>,
    tooltip: Option<TooltipBuilder>,
    on_secondary_mouse_down: Option<MouseDownHandler>,
    children: SmallVec<[AnyElement; 2]>,
    always_show_disclosure_icon: bool,
    overflow_x: bool,
    focused: Option<bool>,
    dock: Option<DockSide>,
    height: Option<DefiniteLength>,
    aria: AriaProperties,
}

/// What the person can do with an item, and has done.
struct ItemState {
    disabled: bool,
    selected: bool,
    /// Whether the item changes its background under the pointer and when it is selected.
    selectable: bool,
}

/// The outline of an item.
#[derive(Default)]
struct ItemShape {
    /// Whether the indent is a margin around the item, not a part of it.
    inset: bool,
    outlined: bool,
    rounded: bool,
}

impl ListItem {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            group_name: None,
            state: ItemState {
                disabled: false,
                selected: false,
                selectable: true,
            },
            shape: ItemShape::default(),
            spacing: ListItemSpacing::Dense,
            indent_level: 0,
            indent_step_size: px(12.),
            start_slot: None,
            end_slot: None,
            end_slot_visibility: EndSlotVisibility::default(),
            toggle: None,
            on_click: None,
            on_secondary_mouse_down: None,
            on_toggle: None,
            on_hover: None,
            tooltip: None,
            children: SmallVec::new(),
            always_show_disclosure_icon: false,
            overflow_x: false,
            focused: None,
            dock: None,
            height: None,
            aria: AriaProperties::default(),
        }
    }
}
