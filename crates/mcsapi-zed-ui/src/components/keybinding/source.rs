//! Where a [`KeyBinding`](super::KeyBinding) gets its keystrokes: an action, or a fixed list.

use std::rc::Rc;

use gpui::{Action, App, FocusHandle, KeybindingKeystroke, Window};
use itertools::Itertools;

use super::{KeyBinding, text::keystroke_text};
use crate::prelude::*;

#[derive(Debug)]
pub(super) enum Source {
    Action {
        action: Box<dyn Action>,
        focus_handle: Option<FocusHandle>,
    },
    Keystrokes {
        /// A keybinding consists of a set of keystrokes,
        /// where each keystroke is a key and a set of modifier keys.
        /// More than one keystroke produces a chord.
        ///
        /// This should always contain at least one keystroke.
        keystrokes: Rc<[KeybindingKeystroke]>,
    },
}

impl Clone for Source {
    fn clone(&self) -> Self {
        match self {
            Source::Action {
                action,
                focus_handle,
            } => Source::Action {
                action: action.boxed_clone(),
                focus_handle: focus_handle.clone(),
            },
            Source::Keystrokes { keystrokes } => Source::Keystrokes {
                keystrokes: keystrokes.clone(),
            },
        }
    }
}

impl KeyBinding {
    #[must_use]
    pub fn has_binding(&self, window: &Window) -> bool {
        match &self.source {
            Source::Action {
                action,
                focus_handle: Some(focus),
            } => window
                .highest_precedence_binding_for_action_in(action.as_ref(), focus)
                .or_else(|| window.highest_precedence_binding_for_action(action.as_ref()))
                .is_some(),
            _ => false,
        }
    }

    /// Resolves this keybinding's keystrokes the same way rendering does
    /// (matching the visible accelerator). Returns `None` when there is no
    /// binding.
    fn resolve_keystrokes(&self, window: &Window, cx: &App) -> Option<Vec<KeybindingKeystroke>> {
        let keystrokes = match &self.source {
            Source::Action {
                action,
                focus_handle,
            } => {
                let binding = focus_handle
                    .clone()
                    .or_else(|| window.focused(cx))
                    .and_then(|focus| {
                        window.highest_precedence_binding_for_action_in(action.as_ref(), &focus)
                    })
                    .or_else(|| window.highest_precedence_binding_for_action(action.as_ref()))?;
                binding.keystrokes().to_vec()
            }
            Source::Keystrokes { keystrokes } => keystrokes.to_vec(),
        };
        (!keystrokes.is_empty()).then_some(keystrokes)
    }

    /// Resolves this keybinding to a human-readable shortcut string in the same
    /// platform format shown to sighted users (e.g. `"Ctrl-S"`, `"Command-S"`,
    /// or `"Ctrl-K Ctrl-S"` for a chord), matching the visible accelerator. This
    /// is the format AccessKit's `keyboard_shortcut` property expects. Returns
    /// `None` when there is no binding.
    pub fn keyboard_shortcut_text(&self, window: &Window, cx: &App) -> Option<SharedString> {
        let keystrokes = self.resolve_keystrokes(window, cx)?;
        let text = keystrokes
            .iter()
            .map(|keystroke| {
                keystroke_text(
                    *keystroke.modifiers(),
                    keystroke.key(),
                    self.platform_style,
                    self.vim_mode,
                )
            })
            .join(" ");
        Some(text.into())
    }
}
