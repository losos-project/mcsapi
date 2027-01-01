//! An error as a dialog in a window of its own.

use std::rc::Rc;

use gpui::{
    App, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*,
};

use super::NativeDialog;
use crate::{Button, ButtonVariant, Measure, Tokens, words::t};

/// A callback for after a window is gone, so with no window to pass.
type AppCallback = Rc<dyn Fn(&mut App)>;

/// An [`mcsapi_ui::Error`] as an alert dialog in a [`NativeDialog`] window:
/// the message as the title in the destructive color (the accent for a
/// warning), each cause, miette's help and the code under it, and "Copy
/// details", "Learn more" (when the error names a section and there is
/// documentation) and "OK". The GPUI twin of `mcsapi_components::ErrorDialog`.
/// "OK" and Escape close the window and call [`ErrorDialog::on_close`]. It
/// copies what it draws, so `error` need not outlive the call.
#[must_use = "open it with `dialog.open(cx)`"]
pub struct ErrorDialog {
    title: SharedString,
    window_title: Option<SharedString>,
    lines: Vec<SharedString>,
    code: Option<SharedString>,
    warning: bool,
    details: SharedString,
    doc: Option<mcsapi_ui::DocLink>,
    docs: mcsapi_ui::Docs,
    address_only: bool,
    on_close: Option<AppCallback>,
    focus: Option<gpui::FocusHandle>,
}

impl ErrorDialog {
    /// A dialog for `error`, with "Learn more" reading
    /// [`mcsapi_ui::Docs::from_env`].
    pub fn new(error: &mcsapi_ui::Error) -> Self {
        Self {
            title: error.to_string().into(),
            window_title: None,
            lines: error
                .causes()
                .map(|cause| format!("• {cause}").into())
                .chain(error.help().map(Into::into))
                .collect(),
            code: error.code().map(Into::into),
            warning: error.is_warning(),
            details: error.details().into(),
            doc: error.doc().cloned(),
            docs: mcsapi_ui::Docs::from_env(),
            address_only: false,
            on_close: None,
            focus: None,
        }
    }

    /// Where "Learn more" looks for the documentation, instead of the
    /// environment.
    pub fn docs(mut self, docs: mcsapi_ui::Docs) -> Self {
        self.docs = docs;
        self
    }

    /// Sets the window's title, such as the app's name; "Error", or
    /// "Warning" for a warning, without one.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.window_title = Some(title.into());
        self
    }

    /// Shows the section's address on the published site instead of "Learn
    /// more", for a screen with no browser to open it in.
    pub fn address_only(mut self, address_only: bool) -> Self {
        self.address_only = address_only;
        self
    }

    /// Calls `handler` when the person closes the dialog.
    pub fn on_close(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Opens the dialog's window. The task fails when the platform cannot.
    pub fn open(mut self, cx: &mut App) -> gpui::Task<gpui::Result<gpui::WindowHandle<Self>>> {
        let title = self.window_title.take().unwrap_or_else(|| {
            if self.warning {
                t!("Warning")
            } else {
                t!("Error")
            }
            .into()
        });
        NativeDialog::new(title).open(cx, move |_, cx| Self {
            focus: Some(cx.focus_handle()),
            ..self
        })
    }

    fn close(&self, window: &mut Window, cx: &mut App) {
        if let Some(on_close) = &self.on_close {
            on_close(cx);
        }
        window.remove_window();
    }
}

impl Render for ErrorDialog {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let tone = if self.warning {
            t.primary
        } else {
            t.destructive
        };
        let address = self
            .doc
            .as_ref()
            .filter(|_| self.address_only)
            .and_then(|link| self.docs.online_url(link));
        let muted = |text: SharedString| {
            div()
                .text_size(Measure::text(14.0))
                .text_color(t.muted_foreground)
                .child(text)
        };
        let mut buttons = div()
            .flex()
            .justify_end()
            .gap(Measure::space(8.0))
            .mt(Measure::space(16.0));
        let details = self.details.clone();
        buttons = buttons.child(
            Button::new(t!("Copy details"))
                .id("error-dialog-copy")
                .variant(ButtonVariant::Ghost)
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(details.to_string()));
                }),
        );
        let openable = !self.docs.is_empty() && !self.address_only;
        if let Some(link) = self.doc.clone().filter(|_| openable) {
            let docs = self.docs.clone();
            buttons = buttons.child(
                Button::new(t!("Learn more"))
                    .id("error-dialog-learn-more")
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_, _, _| {
                        if let Err(error) = docs.open(&link) {
                            tracing::warn!(%link, %error, "could not open the documentation");
                        }
                    }),
            );
        }
        buttons = buttons.child(
            Button::new(t!("OK"))
                .id("error-dialog-ok")
                .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
        );
        let content = div()
            .flex()
            .flex_col()
            .gap(Measure::space(6.0))
            .child(
                div()
                    .text_size(Measure::text(18.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tone)
                    .child(self.title.clone()),
            )
            .children(self.lines.iter().cloned().map(muted))
            .children(
                self.code
                    .clone()
                    .map(|code| muted(code).font_family("monospace")),
            )
            .children(address.map(|address| muted(t!("More at %{address}", address).into())))
            .child(buttons);
        let this = cx.entity().downgrade();
        let focus = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
        NativeDialog::frame(window, cx, &focus, content, move |window, cx| {
            if let Some(this) = this.upgrade() {
                this.read(cx)
                    .on_close
                    .clone()
                    .inspect(|on_close| on_close(cx));
            }
            window.remove_window();
        })
    }
}
