//! Drawing a [`TextInput`]: its frame and the keys it answers to.

use gpui::{
    Context, CursorStyle, Focusable as _, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Render, Styled as _, Window, div,
};

use super::{CONTEXT, TextElement, TextInput};
use crate::{Measure, Metrics, Tokens};

impl Render for TextInput {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let element = div()
            .id(("text-input", cx.entity_id()))
            .flex()
            .w_full()
            .line_height(Metrics::line(self.size))
            .text_size(Measure::text(self.size))
            .text_color(Tokens::get(cx).foreground)
            .child(TextElement { input: cx.entity() });
        let element = self.describe(element, cx);
        if self.mode.disabled {
            return element;
        }
        element
            .key_context(CONTEXT)
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
    }
}
