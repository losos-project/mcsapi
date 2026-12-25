//! How a [`ButtonLike`] handles clicks and shows its tooltips.

use super::ButtonLike;
use crate::prelude::*;
use gpui::{ClickEvent, MouseButton, MouseClickEvent, MouseDownEvent, MouseUpEvent, Stateful};

impl ButtonLike {
    /// Passes clicks to the button's handlers, unless it is disabled.
    pub(super) fn with_clicks_and_tooltips(&mut self, button: Stateful<Div>) -> Stateful<Div> {
        button
            .when_some(
                self.on_right_click.take().filter(|_| !self.disabled),
                |this, on_right_click| {
                    this.on_mouse_down(MouseButton::Right, |_event, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_mouse_up(
                        MouseButton::Right,
                        move |event, window, cx| {
                            cx.stop_propagation();
                            on_right_click(&Self::right_click(event), window, cx);
                        },
                    )
                },
            )
            .when_some(
                self.on_click.take().filter(|_| !self.disabled),
                |this, on_click| {
                    this.on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                        .on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            (on_click)(event, window, cx);
                        })
                },
            )
            .when_some(self.tooltip.take(), |this, tooltip| {
                this.tooltip(move |window, cx| tooltip(window, cx))
            })
            .when_some(self.hoverable_tooltip.take(), |this, tooltip| {
                this.hoverable_tooltip(move |window, cx| tooltip(window, cx))
            })
    }

    /// The click that ends with `event`, which GPUI makes only for the left button.
    fn right_click(event: &MouseUpEvent) -> ClickEvent {
        ClickEvent::Mouse(MouseClickEvent {
            down: MouseDownEvent {
                button: MouseButton::Right,
                position: event.position,
                modifiers: event.modifiers,
                click_count: 1,
                first_mouse: false,
            },
            up: MouseUpEvent {
                button: MouseButton::Right,
                position: event.position,
                modifiers: event.modifiers,
                click_count: 1,
            },
        })
    }
}
