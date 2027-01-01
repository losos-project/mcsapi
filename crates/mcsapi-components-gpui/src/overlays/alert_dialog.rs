//! shadcn's `AlertDialog`.

use std::rc::Rc;

use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div};

use super::{dialog_layer, header};
use crate::{Button, ButtonVariant, Handler, Measure, Tokens, words::t};

/// The button a user chose in an [`AlertDialog`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum AlertDialogAction {
    /// The confirm button.
    Confirm,
    /// The cancel button, Escape, or the backdrop.
    Cancel,
}

/// shadcn's `AlertDialog`: a modal question with confirm and cancel buttons.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct AlertDialog {
    open: bool,
    title: SharedString,
    description: Option<SharedString>,
    confirm: SharedString,
    cancel: SharedString,
    destructive: bool,
    on_action: Option<Handler<AlertDialogAction>>,
}

impl AlertDialog {
    /// An alert dialog titled `title`, drawn while `open`.
    pub fn new(open: bool, title: impl Into<SharedString>) -> Self {
        Self {
            open,
            title: title.into(),
            description: None,
            confirm: t!("Continue").into(),
            cancel: t!("Cancel").into(),
            destructive: false,
            on_action: None,
        }
    }

    /// Sets the description under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the confirm button's text (default "Continue").
    pub fn confirm_text(mut self, text: impl Into<SharedString>) -> Self {
        self.confirm = text.into();
        self
    }

    /// Sets the cancel button's text (default "Cancel").
    pub fn cancel_text(mut self, text: impl Into<SharedString>) -> Self {
        self.cancel = text.into();
        self
    }

    /// Draws the confirm button as destructive.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Calls `handler` with the user's answer.
    pub fn on_action(
        mut self,
        handler: impl Fn(&AlertDialogAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.open {
            return div().into_any_element();
        }
        let t = Tokens::get(cx);
        let handler = self.on_action.unwrap_or_else(|| Rc::new(|_, _, _| {}));
        let answer = |action| {
            let handler = handler.clone();
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                handler(&action, window, cx);
            }
        };
        let title = self.title.clone();
        let content = header(&t, self.title, self.description).child(
            div()
                .flex()
                .justify_end()
                .gap(Measure::space(8.0))
                .mt(Measure::space(16.0))
                .child(
                    Button::new(self.cancel)
                        .variant(ButtonVariant::Outline)
                        .on_click(answer(AlertDialogAction::Cancel)),
                )
                .child(
                    Button::new(self.confirm)
                        .variant(if self.destructive {
                            ButtonVariant::Destructive
                        } else {
                            ButtonVariant::Default
                        })
                        .on_click(answer(AlertDialogAction::Confirm)),
                ),
        );
        let cancel = handler.clone();
        dialog_layer(
            window,
            &t,
            420.0,
            title,
            Rc::new(move |window, cx| cancel(&AlertDialogAction::Cancel, window, cx)),
            content,
        )
    }
}
