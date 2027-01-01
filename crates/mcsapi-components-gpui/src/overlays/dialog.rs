//! shadcn's Dialog.

use std::rc::Rc;

use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
};

use super::{Callback, dialog_layer, header};
use crate::{Measure, Tokens};

/// shadcn's Dialog: a modal panel over a dimmed backdrop. Escape and clicks on
/// the backdrop call [`Dialog::on_close`].
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Dialog {
    open: bool,
    title: SharedString,
    description: Option<SharedString>,
    width: f32,
    on_close: Option<Callback>,
    children: Vec<AnyElement>,
}

impl Dialog {
    /// A dialog titled `title`, drawn while `open`.
    pub fn new(open: bool, title: impl Into<SharedString>) -> Self {
        Self {
            open,
            title: title.into(),
            description: None,
            width: 420.0,
            on_close: None,
            children: Vec::new(),
        }
    }

    /// Sets the description under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the content width (default 420).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Calls `handler` when the user dismisses the dialog.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.open {
            return div().into_any_element();
        }
        let t = Tokens::get(cx);
        let on_close = self.on_close.unwrap_or_else(|| Rc::new(|_, _| {}));
        let title = self.title.clone();
        let content = header(&t, self.title, self.description).child(
            div()
                .flex()
                .flex_col()
                .gap(Measure::space(8.0))
                .mt(Measure::space(8.0))
                .text_size(Measure::text(14.0))
                .children(self.children),
        );
        dialog_layer(window, &t, self.width, title, on_close, content)
    }
}
