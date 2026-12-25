//! Which row is selected when a menu takes the focus, with and without assistive technology.

use super::super::{ContextMenu, ContextMenuEntry};
use crate::prelude::*;
use gpui::{Entity, Focusable, prelude::*};
use gpui::{TestAppContext, VisualTestContext, WindowOptions};
use menu::{SelectNext, SelectPrevious};
use std::{cell::Cell, rc::Rc};

fn focus_menu(menu: &Entity<ContextMenu>, cx: &mut VisualTestContext) {
    cx.update(gpui::Window::blur);
    cx.run_until_parked();
    cx.update(|window, cx| window.focus(&menu.focus_handle(cx), cx));
    cx.run_until_parked();
}

fn assert_focus_selection(cx: &mut TestAppContext, persistent: bool, a11y_enabled: bool) {
    if !a11y_enabled {
        cx.disable_accessibility();
    }
    cx.update(|cx| {
        theme::init(theme::LoadThemes::JustBase, cx);
    });

    let window = cx
        .update(|cx| {
            cx.open_window(WindowOptions::default(), |window, cx| {
                let build_menu = |menu: ContextMenu,
                                  _: &mut Window,
                                  _: &mut Context<ContextMenu>| {
                    menu.header("Options")
                        .entry("First", None, |_, _| {})
                        .separator()
                        .item(
                            ContextMenuEntry::new("Checked").toggleable(IconPosition::Start, true),
                        )
                };
                if persistent {
                    ContextMenu::build_persistent(window, cx, build_menu)
                } else {
                    ContextMenu::build(window, cx, build_menu)
                }
            })
        })
        .expect("open menu window");
    let menu = window.root(cx).expect("menu root");
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let focus_events = Rc::new(Cell::new(0));
    cx.update(|window, cx| {
        assert_eq!(window.is_a11y_enabled(), a11y_enabled);
        assert!(!window.is_a11y_active());
        let focus_events = focus_events.clone();
        window
            .on_focus_in(&menu.focus_handle(cx), cx, move |_, _| {
                focus_events.set(focus_events.get() + 1);
            })
            .detach();
        window.activate_window();
    });
    cx.run_until_parked();

    menu.read_with(&cx, |menu, _| {
        assert_eq!(menu.selected_index, None);
        assert_eq!(menu.suppress_focus_selection, !a11y_enabled);
    });
    focus_menu(&menu, &mut cx);
    assert_eq!(focus_events.get(), 1);
    assert_eq!(
        menu.read_with(&cx, |menu, _| menu.selected_index),
        a11y_enabled.then_some(3),
    );

    cx.dispatch_action(SelectNext);
    assert_eq!(
        menu.read_with(&cx, |menu, _| menu.selected_index),
        Some(1),
        "SelectNext right after opening should select the first selectable entry",
    );
    cx.dispatch_action(SelectNext);
    assert_eq!(menu.read_with(&cx, |menu, _| menu.selected_index), Some(3));
    cx.dispatch_action(SelectPrevious);
    assert_eq!(menu.read_with(&cx, |menu, _| menu.selected_index), Some(1));

    focus_menu(&menu, &mut cx);
    assert_eq!(focus_events.get(), 2);
    assert_eq!(menu.read_with(&cx, |menu, _| menu.selected_index), Some(1));

    menu.update(&mut cx, |menu, cx| {
        menu.clear_selected();
        if a11y_enabled {
            menu.suppress_focus_selection = true;
        }
        cx.notify();
    });
    focus_menu(&menu, &mut cx);
    assert_eq!(focus_events.get(), 3);
    menu.read_with(&cx, |menu, _| {
        assert_eq!(menu.selected_index, None);
        assert_eq!(menu.suppress_focus_selection, !a11y_enabled);
    });

    focus_menu(&menu, &mut cx);
    assert_eq!(focus_events.get(), 4);
    assert_eq!(
        menu.read_with(&cx, |menu, _| menu.selected_index),
        a11y_enabled.then_some(3),
    );
}

#[gpui::test]
fn focus_selection_with_accessibility(cx: &mut TestAppContext) {
    assert_focus_selection(cx, false, true);
}

#[gpui::test]
fn focus_selection_without_accessibility(cx: &mut TestAppContext) {
    assert_focus_selection(cx, false, false);
}

#[gpui::test]
fn persistent_focus_selection_with_accessibility(cx: &mut TestAppContext) {
    assert_focus_selection(cx, true, true);
}

#[gpui::test]
fn persistent_focus_selection_without_accessibility(cx: &mut TestAppContext) {
    assert_focus_selection(cx, true, false);
}
