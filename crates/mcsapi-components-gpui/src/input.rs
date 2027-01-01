//! The editable text behind [`Input`](crate::Input) and [`Textarea`](crate::Textarea).
//!
//! Adapted from GPUI's `input` example (Copyright 2022 - 2025 Zed Industries,
//! Inc., Apache-2.0), extended with multiple lines, masking, and theme colors.

use std::ops::Range;

use gpui::{
    App, Bounds, Context, FocusHandle, Focusable, Pixels, ShapedLine, SharedString, Window, px,
};

use crate::Metrics;

mod access;
mod edit;
mod element;
mod ime;
mod keys;
mod marks;
mod offsets;
mod render;
mod selection;

use element::TextElement;
use keys::CONTEXT;
pub use keys::bind_text_input_keys;

/// Editable text with a cursor, selection, clipboard, and IME support.
///
/// Create one per field with `cx.new(|cx| TextInput::new(cx))` and draw it with
/// [`Input`](crate::Input) or [`Textarea`](crate::Textarea). Read the text
/// with [`TextInput::text`]; observe the entity to hear about edits.
pub struct TextInput {
    focus_handle: FocusHandle,
    content: String,
    placeholder: SharedString,
    label: SharedString,
    mode: Mode,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    lines: Vec<(usize, ShapedLine)>,
    last_bounds: Option<Bounds<Pixels>>,
    /// How far the lines are slid left for the cursor to be in the field.
    slid: Pixels,
    line_height: Pixels,
    pub(crate) size: f32,
    is_selecting: bool,
}

/// What a [`TextInput`] lets the person do.
#[derive(Default)]
struct Mode {
    /// Every character shows as a dot.
    masked: bool,
    multiline: bool,
    disabled: bool,
}

impl TextInput {
    /// An empty single-line field.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            content: String::new(),
            placeholder: SharedString::default(),
            label: SharedString::default(),
            mode: Mode::default(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            lines: Vec::new(),
            last_bounds: None,
            slid: px(0.0),
            line_height: Metrics::line(14.0),
            size: 14.0,
            is_selecting: false,
        }
    }

    /// Sets the font size in pixels, 14 unless this says otherwise.
    #[must_use]
    pub fn text_size(mut self, size: f32) -> Self {
        self.size = size;
        self.line_height = Metrics::line(size);
        self
    }

    /// Shows every character as a dot, for passwords.
    #[must_use]
    pub fn masked(mut self, masked: bool) -> Self {
        self.mode.masked = masked;
        self
    }

    /// Lets Enter insert line breaks.
    #[must_use]
    pub fn multiline(mut self, multiline: bool) -> Self {
        self.mode.multiline = multiline;
        self
    }

    /// Masks or reveals the text, for a "show password" control.
    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<Self>) {
        self.mode.masked = masked;
        cx.notify();
    }

    /// Whether the text is shown as dots.
    #[must_use]
    pub fn is_masked(&self) -> bool {
        self.mode.masked
    }

    /// Makes the field read-only and unfocusable while `true`.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.mode.disabled = disabled;
    }

    /// Whether the field is read-only.
    #[must_use]
    pub fn is_disabled(&self) -> bool {
        self.mode.disabled
    }

    /// Starts with `text` and the cursor at its end.
    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self
    }

    /// The current text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.content
    }

    /// Replaces the text and puts the cursor at its end.
    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self.marked_range = None;
        cx.notify();
    }

    /// The cursor's byte offset into [`TextInput::text`]: the moving end of
    /// the selection, which is the whole selection's edge when none is made.
    #[must_use]
    pub fn cursor(&self) -> usize {
        self.cursor_offset()
    }

    /// Lines the field shows at least, from its text.
    pub(crate) fn line_count(&self) -> usize {
        self.content.split('\n').count()
    }

    /// Puts keyboard focus in the field, with the cursor at the end of the
    /// text, unless it is disabled.
    pub fn focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.mode.disabled {
            window.focus(&self.focus_handle, cx);
            cx.notify();
        }
    }

    pub(crate) fn move_cursor(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.move_to(offset, cx);
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
