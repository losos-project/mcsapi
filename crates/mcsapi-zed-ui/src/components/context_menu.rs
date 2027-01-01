mod add_actions;
mod add_entries;
mod add_items;
mod aside;
mod confirm;
mod empty;
mod entry;
mod item;
mod mark;
mod persistent;
mod render;
mod render_entry;
mod render_item;
mod render_panel;
mod render_submenu;
mod selection;
mod settings;
mod submenu;
mod submenu_container;
mod submenu_selection;
#[cfg(test)]
mod tests;

pub use aside::*;
pub use entry::*;
pub use item::*;
pub use mark::*;

use crate::{ListItemSpacing, prelude::*};
use gpui::{
    Action, App, Bounds, DismissEvent, Entity, EventEmitter, FocusHandle, Focusable, Pixels,
    Subscription, prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use submenu::SubmenuState;
use web_time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum HoverTarget {
    #[default]
    None,
    MainMenu,
    Submenu,
}

/// Fills an empty menu with its rows. Submenus and menus that rebuild themselves keep it.
type MenuContents = Rc<dyn Fn(ContextMenu, &mut Window, &mut Context<ContextMenu>) -> ContextMenu>;

/// Runs when a row is chosen, with the focus that the menu's actions are for.
type MenuEntryHandler = Rc<dyn Fn(Option<&FocusHandle>, &mut Window, &mut App)>;

/// What a menu does after a row was chosen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum AfterConfirm {
    Close,
    StayOpen,
}

/// The row whose submenu is open or about to open, as the pointer meets it.
#[derive(Default)]
struct SubmenuTrigger {
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    mouse_down: bool,
    safety_threshold_x: Option<Pixels>,
}

pub struct ContextMenu {
    builder: Option<MenuContents>,
    items: Vec<ContextMenuItem>,
    focus_handle: FocusHandle,
    action_context: Option<FocusHandle>,
    selected_index: Option<usize>,
    delayed: bool,
    clicked: bool,
    end_slot_action: Option<Box<dyn Action>>,
    key_context: SharedString,
    _on_blur_subscription: Subscription,
    after_confirm: AfterConfirm,
    fixed_width: Option<DefiniteLength>,
    spacing: ListItemSpacing,
    main_menu: Option<Entity<ContextMenu>>,
    main_menu_observed_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    // Docs aide-related fields
    documentation_aside: Option<(usize, DocumentationAside)>,
    aside_trigger_bounds: Rc<RefCell<HashMap<usize, Bounds<Pixels>>>>,
    // Submenu-related fields
    submenu_state: SubmenuState,
    hover_target: HoverTarget,
    submenu_trigger: SubmenuTrigger,
    ignore_blur_until: Option<Instant>,
    /// When set to true, the next `on_focus_in` callback will not automatically
    /// select an item. This prevents a visual flash where a submenu close in
    /// `on_hover(false)` returns focus to the main menu and `on_focus_in`
    /// re-selects the first item before the next `on_hover(true)` clears it.
    /// Always true when accessibility support is disabled.
    suppress_focus_selection: bool,
}

impl Focusable for ContextMenu {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EventEmitter<DismissEvent> for ContextMenu {}

impl FluentBuilder for ContextMenu {}

impl ContextMenu {
    #[inline]
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        build_menu: impl FnOnce(Self, &mut Window, &mut Context<Self>) -> Self,
    ) -> Self {
        let menu = Self::new_inner(window, cx);
        build_menu(menu, window, cx)
    }

    pub fn build(
        window: &mut Window,
        cx: &mut App,
        f: impl FnOnce(Self, &mut Window, &mut Context<Self>) -> Self,
    ) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx, f))
    }
}
