//! The empty menu that every way to build one starts with.

use super::{AfterConfirm, ContextMenu, HoverTarget, SubmenuTrigger, submenu::SubmenuState};
use crate::{ListItemSpacing, prelude::*};
use gpui::{FocusHandle, Focusable, Subscription};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use web_time::Instant;

impl ContextMenu {
    /// A menu without rows that takes the focus, and closes when it loses it.
    #[inline(never)]
    pub(super) fn new_inner(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        let on_blur = Self::cancel_on_blur(&focus_handle, window, cx);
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

        Self::empty(focus_handle, on_blur, window)
    }

    /// Cancels the menu when it loses the focus, except to its own submenu.
    pub(super) fn cancel_on_blur(
        focus_handle: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.on_blur(focus_handle, window, |menu: &mut Self, window, cx| {
            if let Some(ignore_until) = menu.ignore_blur_until {
                if Instant::now() < ignore_until {
                    return;
                }
                menu.ignore_blur_until = None;
            }

            if menu.main_menu.is_none()
                && let SubmenuState::Open(open_submenu) = &menu.submenu_state
            {
                let submenu_focus = open_submenu.entity.read(cx).focus_handle(cx);
                if submenu_focus.contains_focused(window, cx) {
                    return;
                }
            }

            menu.cancel(&menu::Cancel, window, cx);
        })
    }

    /// A menu without rows. `on_blur` is what happens when it loses the focus.
    pub(super) fn empty(focus_handle: FocusHandle, on_blur: Subscription, window: &Window) -> Self {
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
            _on_blur_subscription: on_blur,
            after_confirm: AfterConfirm::Close,
            fixed_width: None,
            spacing: ListItemSpacing::default(),
            main_menu: None,
            main_menu_observed_bounds: Rc::new(Cell::new(None)),
            documentation_aside: None,
            aside_trigger_bounds: Rc::new(RefCell::new(HashMap::default())),
            submenu_state: SubmenuState::Closed,
            hover_target: HoverTarget::MainMenu,
            submenu_trigger: SubmenuTrigger::default(),
            ignore_blur_until: None,
            suppress_focus_selection: !window.is_a11y_enabled(),
        }
    }
}
