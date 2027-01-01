//! The component preview of [`KeyBinding`].

use std::rc::Rc;

use gpui::{AnyElement, App, IntoElement, KeybindingKeystroke, Keystroke, Window};

use super::KeyBinding;
use crate::{PlatformStyle, prelude::*};

impl Component for KeyBinding {
    fn scope() -> ComponentScope {
        ComponentScope::Typography
    }

    fn name() -> &'static str {
        "KeyBinding"
    }

    fn description() -> &'static str {
        "A component that displays a key binding, \
        supporting different platform styles and vim mode."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        fn keybinding(input: &'static str) -> KeyBinding {
            let keystrokes: Rc<[KeybindingKeystroke]> = input
                .split_whitespace()
                .filter_map(|chunk| Keystroke::parse(chunk).ok())
                .map(KeybindingKeystroke::from_keystroke)
                .collect::<Vec<_>>()
                .into();
            KeyBinding::from_keystrokes(keystrokes, false)
        }

        v_flex()
            .gap_6()
            .children(vec![
                example_group_with_title(
                    "Platform Styles",
                    vec![
                        single_example(
                            "Mac Style",
                            keybinding("cmd-s")
                                .platform_style(PlatformStyle::Mac)
                                .into_any_element(),
                        ),
                        single_example(
                            "Linux Style",
                            keybinding("ctrl-s")
                                .platform_style(PlatformStyle::Linux)
                                .into_any_element(),
                        ),
                        single_example(
                            "Windows Style",
                            keybinding("ctrl-s")
                                .platform_style(PlatformStyle::Windows)
                                .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "Vim Mode Style",
                    vec![
                        single_example(
                            "Simple",
                            keybinding("s")
                                .platform_style(PlatformStyle::Mac)
                                .vim_mode(true)
                                .into_any_element(),
                        ),
                        single_example(
                            "With Modifiers",
                            keybinding("ctrl-s")
                                .platform_style(PlatformStyle::Linux)
                                .vim_mode(true)
                                .into_any_element(),
                        ),
                        single_example(
                            "With other special key",
                            keybinding("ctrl-escape")
                                .platform_style(PlatformStyle::Windows)
                                .vim_mode(true)
                                .into_any_element(),
                        ),
                    ],
                ),
            ])
            .into_any_element()
    }
}
