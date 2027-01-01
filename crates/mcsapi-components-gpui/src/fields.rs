//! Text fields: the frames around a [`TextInput`].

use gpui::{
    App, Entity, IntoElement, MouseButton, ParentElement, Pixels, RenderOnce, SharedString, Styled,
    TextRun, Window, div, prelude::*, px,
};

use crate::{Measure, Metrics, TextInput, Tokens};

/// shadcn's Input: a single-line field around a [`TextInput`].
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Input {
    text: Entity<TextInput>,
    width: Option<f32>,
    rows: usize,
    pad: (f32, f32),
}

impl Input {
    /// A field showing `input`.
    pub fn new(input: &Entity<TextInput>) -> Self {
        Self {
            text: input.clone(),
            width: None,
            rows: 1,
            pad: (12.0, 8.0),
        }
    }

    /// Sets the room beside and above the text, 12 and 8 px otherwise, as
    /// for a touchscreen: [`Measure::space`] makes it smaller without one.
    pub fn padding(mut self, x: f32, y: f32) -> Self {
        self.pad = (x, y);
        self
    }

    /// Sets the width in pixels; it fills its parent otherwise.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

fn text_frame(input: &Input, window: &Window, cx: &App) -> gpui::Div {
    let t = Tokens::get(cx);
    let state = input.text.read(cx);
    let focused = state.is_focused(window);
    let disabled = state.is_disabled();
    let entity = input.text.clone();
    let mut frame = div()
        .flex_none()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            // The text only covers its lines; let the whole frame take focus.
            entity.update(cx, |input, cx| {
                if !input.is_focused(window) {
                    let end = input.text().len();
                    input.focus(window, cx);
                    input.move_cursor(end, cx);
                }
            });
        })
        .px(Measure::space(input.pad.0))
        .py(Measure::space(input.pad.1))
        .min_h(Metrics::line(state.size) * input.rows + Measure::space(8.0) * 2)
        .bg(t.field)
        .border_1()
        .border_color(if focused { t.ring } else { t.border })
        .rounded(t.radius)
        .child(input.text.clone());
    frame = match input.width {
        Some(width) => frame.w(px(width)).max_w_full(),
        None => frame.w_full(),
    };
    if disabled {
        frame = frame.opacity(0.5);
    }
    frame
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        text_frame(&self, window, cx)
    }
}

/// shadcn's Textarea: a multi-line field around a [`TextInput`] made with
/// [`TextInput::multiline`].
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Textarea {
    field: Input,
    wide: bool,
}

impl Textarea {
    /// A field showing `input`, three lines tall until it holds more.
    pub fn new(input: &Entity<TextInput>) -> Self {
        Self {
            field: Input {
                rows: 3,
                ..Input::new(input)
            },
            wide: false,
        }
    }

    /// Sets the minimum height in lines.
    pub fn rows(mut self, rows: usize) -> Self {
        self.field.rows = rows.max(1);
        self
    }

    /// Grows as wide as its longest line, for a field inside a
    /// [`ScrollArea::both`](crate::ScrollArea::both).
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// Sets the width in pixels; it fills its parent otherwise.
    pub fn width(mut self, width: f32) -> Self {
        self.field.width = Some(width);
        self
    }

    /// How wide the frame is around the longest line of `input`, in the
    /// font `window` is drawing in.
    fn around(input: &Input, window: &Window, cx: &App) -> Pixels {
        let style = window.text_style();
        let state = input.text.read(cx);
        let size = Measure::text(state.size);
        let text = state.display_text();
        let widths = text.split('\n').map(|line| {
            let run = TextRun {
                len: line.len(),
                font: style.font(),
                color: style.color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = SharedString::from(line.to_owned());
            window.text_system().shape_line(line, size, &[run], None)
        });
        let widest = widths
            .map(|line| line.width)
            .fold(Pixels::ZERO, Pixels::max);
        // The room beside the text, the frame's border and the cursor.
        widest + Measure::space(input.pad.0) * 2 + px(4.0)
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let wide = self.wide.then(|| Self::around(&self.field, window, cx));
        text_frame(&self.field, window, cx).when_some(wide, gpui::Styled::min_w)
    }
}
