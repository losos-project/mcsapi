//! Dialogs in a window of their own.

use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, TaskExt, Window, div};
use mcsapi_components_gpui::{
    Button, ButtonVariant, ErrorDialog, Measure, NativeDialog, Tokens, typography,
};
use mcsapi_ui::dialog::{ActionRole, DialogAction};

use super::{GalleryView, any, row, rows};
use crate::sample::Sample;

/// The Native Dialog specimen's window.
struct SampleDialog {
    focus: gpui::FocusHandle,
}

impl Render for SampleDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let content = div()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .child(typography::large(&t, "A window of its own"))
            .child(typography::muted(
                &t,
                "The window system keeps it over the gallery until it closes.",
            ))
            .child(
                NativeDialog::actions(
                    &[
                        DialogAction::new("Cancel", ActionRole::Cancel),
                        DialogAction::new("Close", ActionRole::Default),
                    ],
                    |_, window, _| window.remove_window(),
                )
                .mt(Measure::space(8.0)),
            );
        let focus = self.focus.clone();
        NativeDialog::frame(window, cx, &focus, content, |window, _| {
            window.remove_window();
        })
    }
}

pub(super) fn native_dialog(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([row(
        t,
        "Window",
        [any(Button::new("Open window")
            .variant(ButtonVariant::Outline)
            .on_click(|_, _, cx| {
                NativeDialog::new("mcsapi widget gallery")
                    .open(cx, |_, cx| SampleDialog {
                        focus: cx.focus_handle(),
                    })
                    .detach_and_log_err(cx);
            }))],
    )])
}

pub(super) fn error_dialog(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([row(
        t,
        "Full report",
        [any(Button::new("Apply theme")
            .variant(ButtonVariant::Outline)
            .on_click(|_, _, cx| {
                ErrorDialog::new(&Sample::error())
                    .docs(Sample::docs())
                    .title("mcsapi widget gallery")
                    .open(cx)
                    .detach_and_log_err(cx);
            }))],
    )])
}
