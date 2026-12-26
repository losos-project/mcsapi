mod globals;
mod key;
mod modifiers;
mod preview;
mod render;
mod source;
#[cfg(test)]
mod tests;
mod text;

use std::rc::Rc;

use gpui::{Action, App, FocusHandle, IntoElement, KeybindingKeystroke};

use crate::{PlatformStyle, prelude::*};

pub use key::{Key, KeyIcon};
pub use modifiers::render_modifiers;
pub use render::render_keybinding_keystroke;
use source::Source;
pub use text::{
    text_for_action, text_for_keybinding_keystrokes, text_for_keystroke, text_for_keystrokes,
};

#[derive(Clone, Debug, IntoElement, RegisterComponent)]
pub struct KeyBinding {
    source: Source,
    size: Option<AbsoluteLength>,
    style: KeyBindingStyle,
    color: Option<Color>,
    /// The [`PlatformStyle`] to use when displaying this keybinding.
    platform_style: PlatformStyle,
    /// Determines whether the keybinding is meant for vim mode.
    vim_mode: bool,
    /// Indicates whether the keybinding is currently disabled.
    disabled: bool,
}

/// Controls how a [`KeyBinding`] is presented.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyBindingStyle {
    /// Render each key using compact key dimensions and muted colors.
    #[default]
    Default,
    /// Render keys and modifier symbols using the same metrics and colors as a [`Label`].
    Label,
}

impl KeyBinding {
    /// Returns the highest precedence keybinding for an action. This is the last binding added to
    /// the keymap. User bindings are added after built-in bindings so that they take precedence.
    pub fn for_action(action: &dyn Action, cx: &App) -> Self {
        Self::new(action, None, cx)
    }

    /// Like `for_action`, but lets you specify the context from which keybindings are matched.
    pub fn for_action_in(action: &dyn Action, focus: &FocusHandle, cx: &App) -> Self {
        Self::new(action, Some(focus.clone()), cx)
    }

    pub fn new(action: &dyn Action, focus_handle: Option<FocusHandle>, cx: &App) -> Self {
        Self {
            source: Source::Action {
                action: action.boxed_clone(),
                focus_handle,
            },
            size: None,
            style: KeyBindingStyle::Default,
            color: None,
            vim_mode: KeyBinding::is_vim_mode(cx),
            platform_style: PlatformStyle::platform(),
            disabled: false,
        }
    }

    #[must_use]
    pub fn from_keystrokes(keystrokes: Rc<[KeybindingKeystroke]>, vim_mode: bool) -> Self {
        Self {
            source: Source::Keystrokes { keystrokes },
            size: None,
            style: KeyBindingStyle::Default,
            color: None,
            vim_mode,
            platform_style: PlatformStyle::platform(),
            disabled: false,
        }
    }

    /// Sets the [`PlatformStyle`] for this [`KeyBinding`].
    #[must_use]
    pub fn platform_style(mut self, platform_style: PlatformStyle) -> Self {
        self.platform_style = platform_style;
        self
    }

    /// Sets the size for this [`KeyBinding`].
    #[must_use]
    pub fn size(mut self, size: impl Into<AbsoluteLength>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Sets how this keybinding is presented.
    #[must_use]
    pub fn style(mut self, style: KeyBindingStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the color used to render the keybinding.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets whether this keybinding is currently disabled.
    /// Disabled keybinds will be rendered in a dimmed state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn vim_mode(mut self, vim_mode: bool) -> Self {
        self.vim_mode = vim_mode;
        self
    }
}
