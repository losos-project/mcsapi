//! A press on the action slot must not reach the row under it.

use super::ThreadItem;
use crate::prelude::*;
use gpui::{Background, Modifiers, MouseButton, TestAppContext, VisualTestContext, point};

#[gpui::test]
fn test_thread_action_padding_preserves_row_background(cx: &mut TestAppContext) {
    cx.update(|cx| {
        theme::init(theme::LoadThemes::JustBase, cx);
    });
    let (view, cx) = cx.add_window_view(|_, _| ThreadItemTestView { clicks: 0 });
    let action_bounds = cx.debug_bounds("ACTION_SLOT").expect("action bounds");
    let position = point(action_bounds.left() + px(2.), action_bounds.center().y);
    cx.simulate_mouse_move(position, None, Modifiers::default());
    let before = painted_backgrounds(cx);
    cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::default());
    assert_eq!(painted_backgrounds(cx), before);
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::default());
    assert_eq!(view.read_with(cx, |view, _| view.clicks), 0);

    let position = point(px(25.), action_bounds.center().y);
    cx.simulate_mouse_move(position, None, Modifiers::default());
    cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::default());
    let active = cx.update(|_, cx| Background::from(cx.theme().colors().ghost_element_active));
    assert_eq!(painted_backgrounds(cx).first(), Some(&active));
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::default());
    assert_eq!(view.read_with(cx, |view, _| view.clicks), 1);
}

struct ThreadItemTestView {
    clicks: usize,
}

impl Render for ThreadItemTestView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(20.)).child(
            div().w(px(400.)).child(
                ThreadItem::new("thread", "Thread")
                    .hovered(true)
                    .action_slot(
                        div()
                            .debug_selector(|| "ACTION_SLOT".to_owned())
                            .pl(px(16.))
                            .child(
                                IconButton::new("action", IconName::Archive).on_click(|_, _, _| {}),
                            ),
                    )
                    .on_click(cx.listener(|view, _, _, _| view.clicks += 1)),
            ),
        )
    }
}

fn painted_backgrounds(cx: &mut VisualTestContext) -> Vec<Background> {
    cx.update(|window, _| {
        window
            .painted_quads()
            .into_iter()
            .map(|quad| quad.background)
            .collect()
    })
}
