//! Dialogs in a window of their own.

use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, Window, div, px};
use mcsapi_components_gpui::{
    Button, ButtonVariant, ErrorDialog, NativeDialog, Tokens, typography,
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
            .gap(px(8.0))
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
                .mt(px(8.0)),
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
                let opened =
                    NativeDialog::new("mcsapi widget gallery").open(cx, |_, cx| SampleDialog {
                        focus: cx.focus_handle(),
                    });
                if let Err(error) = opened {
                    tracing::warn!(%error, "could not open the dialog window");
                }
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
                let dialog = ErrorDialog::new(&Sample::error())
                    .docs(Sample::docs())
                    .title("mcsapi widget gallery");
                if let Err(error) = dialog.open(cx) {
                    tracing::warn!(%error, "could not open the dialog window");
                }
            }))],
    )])
}
