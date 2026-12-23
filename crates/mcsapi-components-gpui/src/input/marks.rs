//! What a [`TextInput`] draws over its lines, and how far they are slid so
//! the cursor stays in a field that is narrower than its text.

use gpui::{Bounds, PaintQuad, Pixels, ShapedLine, Window, fill, point, px, size};

use super::TextInput;
use crate::Tokens;

/// The selection and the cursor of a [`TextInput`].
pub(super) struct Marks {
    pub(super) quads: Vec<PaintQuad>,
    pub(super) cursor: Option<PaintQuad>,
}

impl Marks {
    /// How wide the cursor is.
    const CURSOR: Pixels = px(1.5);
    /// How far a selected line break reaches past its line.
    const BREAK: Pixels = px(6.0);

    /// The marks over `lines` of `input`, `line_height` apart from the top
    /// left of `at`.
    pub(super) fn new(
        input: &TextInput,
        lines: &[(usize, ShapedLine)],
        at: Bounds<Pixels>,
        line_height: Pixels,
        tokens: &Tokens,
    ) -> Self {
        let selection = input.to_display(input.selected_range.start)
            ..input.to_display(input.selected_range.end);
        let mut quads = Vec::new();
        for (row, (start, line)) in lines.iter().enumerate() {
            let start = input.to_display(*start);
            let end = start + line.text.len();
            if selection.is_empty() || selection.start > end || selection.end < start {
                continue;
            }
            let top = at.top() + line_height * row as f32;
            let from = line.x_for_index(selection.start.max(start) - start);
            let mut to = line.x_for_index(selection.end.min(end) - start);
            if selection.end > end {
                to += Self::BREAK;
            }
            quads.push(fill(
                Bounds::from_corners(
                    point(at.left() + from, top),
                    point(at.left() + to, top + line_height),
                ),
                tokens.primary.opacity(0.35),
            ));
        }
        let cursor = selection.is_empty().then(|| {
            let (row, x) = input.cursor_place(lines);
            let origin = point(at.left() + x, at.top() + line_height * row as f32);
            fill(
                Bounds::new(origin, size(Self::CURSOR, line_height)),
                tokens.foreground,
            )
        });
        Self { quads, cursor }
    }
}

impl TextInput {
    /// The line the cursor is on, and how far along it.
    fn cursor_place(&self, lines: &[(usize, ShapedLine)]) -> (usize, Pixels) {
        let cursor = self.to_display(self.cursor_offset());
        if self.content.is_empty() {
            return (0, px(0.0));
        }
        let on = lines.iter().enumerate().find_map(|(row, (start, line))| {
            let along = cursor.checked_sub(self.to_display(*start))?;
            (along <= line.text.len()).then(|| (row, line.x_for_index(along)))
        });
        on.unwrap_or_default()
    }

    /// `bounds` moved left by as much as `lines` slide for the cursor to be
    /// in it. A field shows the start of its text until it has the focus.
    pub(super) fn slide(
        &self,
        lines: &[(usize, ShapedLine)],
        bounds: Bounds<Pixels>,
        window: &Window,
    ) -> Bounds<Pixels> {
        if !self.is_focused(window) {
            return bounds;
        }
        let room = (bounds.size.width - Marks::CURSOR).max(px(0.0));
        let widest = lines.iter().map(|(_, line)| line.width);
        let widest = widest.fold(px(0.0), Pixels::max);
        let (_, x) = self.cursor_place(lines);
        let slid = self.slid.min(x).max(x - room);
        let slid = slid.min((widest - room).max(px(0.0)));
        Bounds {
            origin: point(bounds.left() - slid, bounds.top()),
            ..bounds
        }
    }

    pub(crate) fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Entity, IntoElement, Render, TestAppContext, Window, px};

    use super::TextInput;
    use crate::Input;

    /// A field too narrow for what is in it.
    struct Narrow(Entity<TextInput>);

    impl Render for Narrow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Input::new(&self.0).width(100.0)
        }
    }

    #[gpui::test]
    fn text_slides_to_keep_the_cursor_in_the_field(cx: &mut TestAppContext) {
        let field = cx.new(|cx| TextInput::new(cx).with_text("a long line ".repeat(8)));
        let (_, cx) = cx.add_window_view(|_, _| Narrow(field.clone()));
        cx.run_until_parked();
        let slid = |cx: &mut gpui::VisualTestContext| field.read_with(cx, |field, _| field.slid);
        assert_eq!(slid(cx), px(0.0), "its start shows until it is used");
        field.update_in(cx, |field, window, cx| field.focus(window, cx));
        cx.run_until_parked();
        assert!(slid(cx) > px(100.0), "then the cursor, which is at the end");
        field.update(cx, |field, cx| field.move_cursor(0, cx));
        cx.run_until_parked();
        assert_eq!(slid(cx), px(0.0), "and the start again with the cursor");
    }
}
