//! What confirming and moving through a menu do.

mod focus_selection;

use super::ContextMenu;
use gpui::DismissEvent;
use gpui::TestAppContext;
use menu::{SelectFirst, SelectNext, SelectPrevious};
use std::{cell::Cell, rc::Rc};

#[gpui::test]
fn confirm_without_selection_dismisses(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let entry_handler_calls = Rc::new(Cell::new(0));
    let context_menu = cx.update(|window, cx| {
        ContextMenu::build(window, cx, {
            let entry_handler_calls = entry_handler_calls.clone();
            move |menu, _, _| {
                menu.header("Header").entry("Entry", None, move |_, _| {
                    entry_handler_calls.set(entry_handler_calls.get() + 1);
                })
            }
        })
    });

    let dismiss_events = Rc::new(Cell::new(0));
    let _subscription = cx.update(|_, cx| {
        let dismiss_events = dismiss_events.clone();
        cx.subscribe(&context_menu, move |_, _: &DismissEvent, _| {
            dismiss_events.set(dismiss_events.get() + 1);
        })
    });

    context_menu.update_in(cx, |context_menu, window, cx| {
        assert_eq!(None, context_menu.selected_index);
        context_menu.confirm(&menu::Confirm, window, cx);
    });
    cx.run_until_parked();

    assert_eq!(
        dismiss_events.get(),
        1,
        "Confirming without a selection should dismiss the menu"
    );
    assert_eq!(
        entry_handler_calls.get(),
        0,
        "Confirming without a selection should not trigger any entry"
    );
}

#[gpui::test]
fn can_navigate_back_over_headers(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let context_menu = cx.update(|window, cx| {
        ContextMenu::build(window, cx, |menu, _, _| {
            menu.header("First header")
                .separator()
                .entry("First entry", None, |_, _| {})
                .separator()
                .separator()
                .entry("Last entry", None, |_, _| {})
                .header("Last header")
        })
    });

    context_menu.update_in(cx, |context_menu, window, cx| {
        assert_eq!(
            None, context_menu.selected_index,
            "No selection is in the menu initially"
        );

        context_menu.select_first(&SelectFirst, window, cx);
        assert_eq!(
            Some(2),
            context_menu.selected_index,
            "Should select first selectable entry, skipping the header and the separator"
        );

        context_menu.select_next(&SelectNext, window, cx);
        assert_eq!(
            Some(5),
            context_menu.selected_index,
            "Should select next selectable entry, skipping 2 separators along the way"
        );

        context_menu.select_next(&SelectNext, window, cx);
        assert_eq!(
            Some(2),
            context_menu.selected_index,
            "Should wrap around to first selectable entry"
        );
    });

    context_menu.update_in(cx, |context_menu, window, cx| {
        assert_eq!(
            Some(2),
            context_menu.selected_index,
            "Should start from the first selectable entry"
        );

        context_menu.select_previous(&SelectPrevious, window, cx);
        assert_eq!(
            Some(5),
            context_menu.selected_index,
            "Should wrap around to previous selectable entry (last)"
        );

        context_menu.select_previous(&SelectPrevious, window, cx);
        assert_eq!(
            Some(2),
            context_menu.selected_index,
            "Should go back to previous selectable entry (first)"
        );
    });

    context_menu.update_in(cx, |context_menu, window, cx| {
        context_menu.select_first(&SelectFirst, window, cx);
        assert_eq!(
            Some(2),
            context_menu.selected_index,
            "Should start from the first selectable entry"
        );

        context_menu.select_previous(&SelectPrevious, window, cx);
        assert_eq!(
            Some(5),
            context_menu.selected_index,
            "Should wrap around to last selectable entry"
        );
        context_menu.select_next(&SelectNext, window, cx);
        assert_eq!(
            Some(2),
            context_menu.selected_index,
            "Should wrap around to first selectable entry"
        );
    });
}
