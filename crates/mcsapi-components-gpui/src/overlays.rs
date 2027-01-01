//! Dialogs, drawn in the window or in [`NativeDialog`] windows of their own.

use std::rc::Rc;

use gpui::{
    AnchoredPositionMode, AnyElement, App, Div, FontWeight, Hsla, IntoElement, KeyDownEvent,
    ParentElement, Role, SharedString, Styled, Window, anchored, canvas, deferred, div, point,
    prelude::*, px,
};

use crate::{Measure, ScrollArea, Tokens};

mod alert_dialog;
mod dialog;
mod error_dialog;
mod native_dialog;

pub use self::{
    alert_dialog::{AlertDialog, AlertDialogAction},
    dialog::Dialog,
    error_dialog::ErrorDialog,
    native_dialog::NativeDialog,
};

/// A callback that needs no argument, such as closing a dialog.
type Callback = Rc<dyn Fn(&mut Window, &mut App)>;

/// A window-sized layer that swallows the pointer and calls `on_press` when
/// it is pressed, for closing menus and dialogs.
pub(crate) fn backdrop(
    window: &Window,
    color: Option<Hsla>,
    on_press: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let viewport = window.viewport_size();
    anchored()
        .position_mode(AnchoredPositionMode::Window)
        .position(point(px(0.0), px(0.0)))
        .child(
            div()
                .id("backdrop")
                .occlude()
                .w(viewport.width)
                .h(viewport.height)
                .when_some(color, gpui::Styled::bg)
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    on_press(window, cx);
                }),
        )
}

/// Calls `on_escape` when Escape is pressed anywhere in the window.
fn escape_listener(on_escape: Callback) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            let on_escape = on_escape.clone();
            window.on_key_event(move |event: &KeyDownEvent, phase, window, cx| {
                if phase.bubble() && event.keystroke.key == "escape" {
                    on_escape(window, cx);
                }
            });
        },
    )
    .size_0()
}

fn dialog_layer(
    window: &Window,
    tokens: &Tokens,
    width: f32,
    title: SharedString,
    on_dismiss: Callback,
    content: Div,
) -> AnyElement {
    let viewport = window.viewport_size();
    let dismiss = on_dismiss.clone();
    let panel = div()
        .id("dialog")
        .role(Role::Dialog)
        .aria_label(title)
        .occlude()
        .w(px(width))
        .p(Measure::space(24.0))
        .max_h(viewport.height)
        .flex()
        .bg(tokens.background)
        .border_1()
        .border_color(tokens.border)
        .rounded(tokens.card_radius())
        .shadow_lg()
        .text_color(tokens.foreground)
        .child(ScrollArea::down("dialog-content").hug().child(content))
        .child(escape_listener(on_dismiss));
    deferred(
        div()
            .child(backdrop(window, Some(tokens.overlay), move |window, cx| {
                dismiss(window, cx);
            }))
            .child(
                anchored()
                    .position_mode(AnchoredPositionMode::Window)
                    .position(point(px(0.0), px(0.0)))
                    .child(
                        div()
                            .w(viewport.width)
                            .h(viewport.height)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(panel),
                    ),
            ),
    )
    .with_priority(10)
    .into_any_element()
}

fn header(tokens: &Tokens, title: SharedString, description: Option<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(Measure::space(6.0))
        .child(
            div()
                .text_size(Measure::text(18.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .children(description.map(|description| {
            div()
                .text_size(Measure::text(14.0))
                .text_color(tokens.muted_foreground)
                .child(description)
        }))
}
