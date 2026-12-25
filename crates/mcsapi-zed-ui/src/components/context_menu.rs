mod add_actions;
mod add_entries;
mod add_items;
mod aside;
mod confirm;
mod entry;
mod item;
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

pub struct ContextMenu {
    builder: Option<Rc<dyn Fn(Self, &mut Window, &mut Context<Self>) -> Self>>,
    items: Vec<ContextMenuItem>,
    focus_handle: FocusHandle,
    action_context: Option<FocusHandle>,
    selected_index: Option<usize>,
    delayed: bool,
    clicked: bool,
    end_slot_action: Option<Box<dyn Action>>,
    key_context: SharedString,
    _on_blur_subscription: Subscription,
    keep_open_on_confirm: bool,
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
    submenu_safety_threshold_x: Option<Pixels>,
    submenu_trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    submenu_trigger_mouse_down: bool,
    ignore_blur_until: Option<Instant>,
    /// When set to true, the next on_focus_in callback will not automatically
    /// select an item. This prevents a visual flash where a submenu close in
    /// on_hover(false) returns focus to the main menu and on_focus_in
    /// re-selects the first item before the next on_hover(true) clears it.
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
    #[inline(always)]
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

    #[inline(never)]
    fn new_inner(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        let _on_blur_subscription = cx.on_blur(
            &focus_handle,
            window,
            |context_menu: &mut ContextMenu, window, cx| {
                if let Some(ignore_until) = context_menu.ignore_blur_until {
                    if Instant::now() < ignore_until {
                        return;
                    } else {
                        context_menu.ignore_blur_until = None;
                    }
                }

                if context_menu.main_menu.is_none() {
                    if let SubmenuState::Open(open_submenu) = &context_menu.submenu_state {
                        let submenu_focus = open_submenu.entity.read(cx).focus_handle.clone();
                        if submenu_focus.contains_focused(window, cx) {
                            return;
                        }
                    }
                }

                context_menu.cancel(&menu::Cancel, window, cx)
            },
        );
        window.refresh();

        if window.is_a11y_enabled() {
            // When the menu first receives focus (i.e. when it opens), move the
            // selection onto a menu item so assistive technology announces a real
            // item rather than the bare menu container. Per the ARIA menu button
            // pattern, opening a menu places focus on a menu item; for select-style
            // menus we prefer the currently-checked item. We only do this when
            // nothing is selected yet so we don't override an existing selection.
            cx.on_focus_in(&focus_handle, window, |context_menu, window, cx| {
                if context_menu.selected_index.is_none() && !context_menu.suppress_focus_selection {
                    context_menu.select_toggled_or_first(window, cx);
                }
                context_menu.suppress_focus_selection = false;
            })
            .detach();
        }

        Self {
            builder: None,
            items: Vec::new(),
            focus_handle,
            action_context: None,
            selected_index: None,
            delayed: false,
            clicked: false,
            end_slot_action: None,
            key_context: SharedString::from("menu"),
            _on_blur_subscription,
            keep_open_on_confirm: false,
            fixed_width: None,
            spacing: ListItemSpacing::default(),
            main_menu: None,
            main_menu_observed_bounds: Rc::new(Cell::new(None)),
            documentation_aside: None,
            aside_trigger_bounds: Rc::new(RefCell::new(HashMap::default())),
            submenu_state: SubmenuState::Closed,
            hover_target: HoverTarget::MainMenu,
            submenu_safety_threshold_x: None,
            submenu_trigger_bounds: Rc::new(Cell::new(None)),
            submenu_trigger_mouse_down: false,
            ignore_blur_until: None,
            suppress_focus_selection: !window.is_a11y_enabled(),
        }
    }
}

impl ContextMenuItem {
    fn is_selectable(&self) -> bool {
        match self {
            ContextMenuItem::Header(_)
            | ContextMenuItem::HeaderWithLink(_, _, _)
            | ContextMenuItem::Separator
            | ContextMenuItem::Label { .. } => false,
            ContextMenuItem::Entry(ContextMenuEntry { disabled, .. }) => !disabled,
            ContextMenuItem::CustomEntry { selectable, .. } => *selectable,
            ContextMenuItem::Submenu { .. } => true,
        }
    }
}
