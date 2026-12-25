//! The component preview of [`Switch`].

use gpui::{
    AnyElement, IntoElement, KeybindingKeystroke, Keystroke, Styled, Window, hsla, prelude::*,
};

use super::{Switch, SwitchColor, SwitchLabelPosition};
use crate::{KeyBinding, ToggleState, prelude::*};

impl Component for Switch {
    fn scope() -> ComponentScope {
        ComponentScope::Input
    }

    fn description() -> &'static str {
        "A switch component that represents binary states like on/off"
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        v_flex()
            .gap_6()
            .children(vec![
                example_group_with_title(
                    "States",
                    vec![
                        single_example(
                            "Off",
                            Switch::new("switch_off", ToggleState::Unselected)
                                .on_click(|_, _, _cx| {})
                                .into_any_element(),
                        ),
                        single_example(
                            "On",
                            Switch::new("switch_on", ToggleState::Selected)
                                .on_click(|_, _, _cx| {})
                                .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "Colors",
                    vec![
                        single_example(
                            "Accent (Default)",
                            Switch::new("switch_accent_style", ToggleState::Selected)
                                .on_click(|_, _, _cx| {})
                                .into_any_element(),
                        ),
                        single_example(
                            "Custom",
                            Switch::new("switch_custom_style", ToggleState::Selected)
                                .color(SwitchColor::Custom(hsla(300.0 / 360.0, 0.6, 0.6, 1.0)))
                                .on_click(|_, _, _cx| {})
                                .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "Disabled",
                    vec![
                        single_example(
                            "Off",
                            Switch::new("switch_disabled_off", ToggleState::Unselected)
                                .disabled(true)
                                .into_any_element(),
                        ),
                        single_example(
                            "On",
                            Switch::new("switch_disabled_on", ToggleState::Selected)
                                .disabled(true)
                                .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "With Label",
                    vec![
                        single_example(
                            "Start Label",
                            Switch::new("switch_with_label_start", ToggleState::Selected)
                                .label("Always save on quit")
                                .label_position(SwitchLabelPosition::Start)
                                .into_any_element(),
                        ),
                        single_example(
                            "End Label",
                            Switch::new("switch_with_label_end", ToggleState::Selected)
                                .label("Always save on quit")
                                .label_position(SwitchLabelPosition::End)
                                .into_any_element(),
                        ),
                        single_example(
                            "Default Size Label",
                            Switch::new("switch_with_label_default_size", ToggleState::Selected)
                                .label("Always save on quit")
                                .label_size(LabelSize::Default)
                                .into_any_element(),
                        ),
                        single_example(
                            "Small Size Label",
                            Switch::new("switch_with_label_small_size", ToggleState::Selected)
                                .label("Always save on quit")
                                .label_size(LabelSize::Small)
                                .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "With Keybinding",
                    vec![single_example(
                        "Keybinding",
                        Switch::new("switch_with_keybinding", ToggleState::Selected)
                            .key_binding(Some(KeyBinding::from_keystrokes(
                                vec![KeybindingKeystroke::from_keystroke(
                                    Keystroke::parse("cmd-s").unwrap(),
                                )]
                                .into(),
                                false,
                            )))
                            .into_any_element(),
                    )],
                ),
            ])
            .into_any_element()
    }
}
