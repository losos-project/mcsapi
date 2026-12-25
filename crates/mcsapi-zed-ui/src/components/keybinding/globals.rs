//! The application-wide settings for key bindings: Vim notation and visibility.

use gpui::{App, Global};

use super::KeyBinding;

struct VimStyle(bool);
impl Global for VimStyle {}

struct KeyBindingVisibility(bool);
impl Global for KeyBindingVisibility {}

impl Default for KeyBindingVisibility {
    fn default() -> Self {
        Self(true)
    }
}

impl KeyBinding {
    pub fn set_vim_mode(cx: &mut App, enabled: bool) {
        cx.set_global(VimStyle(enabled));
    }

    /// Returns whether keybindings use Vim-style notation.
    pub fn is_vim_mode(cx: &App) -> bool {
        cx.try_global::<VimStyle>().is_some_and(|g| g.0)
    }

    /// Sets the application-wide visibility of keybindings.
    pub fn set_default_visibility(cx: &mut App, visible: bool) {
        cx.set_global(KeyBindingVisibility(visible));
        cx.refresh_windows();
    }

    /// Returns whether keybindings are visible application-wide.
    pub fn default_visibility(cx: &mut App) -> bool {
        cx.default_global::<KeyBindingVisibility>().0
    }
}
