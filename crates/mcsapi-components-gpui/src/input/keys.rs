//! The editing actions of a text field and the keys bound to them.

use gpui::{App, KeyBinding, actions};

actions!(
    mcsapi_text_input,
    [
        /// Deletes the selection or the grapheme before the cursor.
        Backspace,
        /// Deletes the selection or the grapheme after the cursor.
        Delete,
        /// Moves the cursor one grapheme left.
        Left,
        /// Moves the cursor one grapheme right.
        Right,
        /// Moves the cursor up one line.
        Up,
        /// Moves the cursor down one line.
        Down,
        /// Extends the selection one grapheme left.
        SelectLeft,
        /// Extends the selection one grapheme right.
        SelectRight,
        /// Selects all text.
        SelectAll,
        /// Moves the cursor to the start of the line.
        Home,
        /// Moves the cursor to the end of the line.
        End,
        /// Inserts a line break in a multi-line field.
        Newline,
        /// Pastes from the clipboard.
        Paste,
        /// Cuts the selection to the clipboard.
        Cut,
        /// Copies the selection to the clipboard.
        Copy,
    ]
);

pub(super) const CONTEXT: &str = "McsapiTextInput";

/// Binds the usual editing keys for text fields. Call once at startup.
pub fn bind_text_input_keys(cx: &mut App) {
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
        KeyBinding::new("enter", Newline, context),
        KeyBinding::new("secondary-a", SelectAll, context),
        KeyBinding::new("secondary-v", Paste, context),
        KeyBinding::new("secondary-c", Copy, context),
        KeyBinding::new("secondary-x", Cut, context),
    ]);
}
