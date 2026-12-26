//! Draws a key binding, one keystroke at a time.

use gpui::{AnyElement, App, IntoElement, KeybindingKeystroke, Window};

use super::{
    Key, KeyBinding, KeyBindingStyle,
    key::{LabelKey, render_key},
    modifiers::render_modifiers_with_style,
    source::Source,
    text::keystroke_text,
};
use crate::{PlatformStyle, h_flex, prelude::*};

impl RenderOnce for KeyBinding {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !Self::default_visibility(cx) {
            return gpui::Empty.into_any_element();
        }

        let render_keybinding = |keystrokes: &[KeybindingKeystroke]| {
            let color = if self.disabled {
                Some(Color::Disabled)
            } else {
                self.color.or(match self.style {
                    KeyBindingStyle::Default => None,
                    KeyBindingStyle::Label => Some(Color::Default),
                })
            };

            h_flex()
                .debug_selector(|| {
                    format!(
                        "KEY_BINDING-{}",
                        keystrokes
                            .iter()
                            .map(|k| k.key().to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                })
                .gap(DynamicSpacing::Base04.rems(cx))
                .flex_none()
                .children(keystrokes.iter().map(|keystroke| {
                    h_flex()
                        .flex_none()
                        .when(self.style == KeyBindingStyle::Default, gpui::Styled::py_0p5)
                        .rounded_xs()
                        .text_color(color.unwrap_or(Color::Muted).color(cx))
                        .children(render_keybinding_keystroke_with_style(
                            keystroke,
                            color,
                            self.size,
                            PlatformStyle::platform(),
                            self.vim_mode,
                            self.style,
                        ))
                }))
                .into_any_element()
        };

        match self.source {
            Source::Action {
                action,
                focus_handle,
            } => focus_handle
                .or_else(|| window.focused(cx))
                .and_then(|focus| {
                    window.highest_precedence_binding_for_action_in(action.as_ref(), &focus)
                })
                .or_else(|| window.highest_precedence_binding_for_action(action.as_ref()))
                .map(|binding| render_keybinding(binding.keystrokes())),
            Source::Keystrokes { keystrokes } => Some(render_keybinding(keystrokes.as_ref())),
        }
        .unwrap_or_else(|| gpui::Empty.into_any_element())
    }
}

pub fn render_keybinding_keystroke(
    keystroke: &KeybindingKeystroke,
    color: Option<Color>,
    size: impl Into<Option<AbsoluteLength>>,
    platform_style: PlatformStyle,
    vim_mode: bool,
) -> Vec<AnyElement> {
    render_keybinding_keystroke_with_style(
        keystroke,
        color,
        size,
        platform_style,
        vim_mode,
        KeyBindingStyle::Default,
    )
}

fn render_keybinding_keystroke_with_style(
    keystroke: &KeybindingKeystroke,
    color: Option<Color>,
    size: impl Into<Option<AbsoluteLength>>,
    platform_style: PlatformStyle,
    vim_mode: bool,
    style: KeyBindingStyle,
) -> Vec<AnyElement> {
    let use_text = vim_mode
        || matches!(
            platform_style,
            PlatformStyle::Linux | PlatformStyle::Windows
        );
    let size = size.into();

    if use_text {
        let text = keystroke_text(
            *keystroke.modifiers(),
            keystroke.key(),
            platform_style,
            vim_mode,
        );
        let element = match style {
            KeyBindingStyle::Default => Key::new(text, color).size(size).into_any_element(),
            KeyBindingStyle::Label => LabelKey::new(text, color).size(size).into_any_element(),
        };
        vec![element]
    } else {
        let mut elements = Vec::new();
        let modifiers = render_modifiers_with_style(
            keystroke.modifiers(),
            platform_style,
            color,
            size,
            true,
            style,
        )
        .collect::<Vec<_>>();
        if style == KeyBindingStyle::Label && !modifiers.is_empty() {
            elements.push(h_flex().children(modifiers).mr_0p5().into_any_element());
        } else {
            elements.extend(modifiers);
        }
        elements.push(render_key(
            keystroke.key(),
            color,
            platform_style,
            size,
            style,
        ));
        elements
    }
}
