//! The component preview of [`SwitchField`].

use gpui::{AnyElement, IntoElement, Styled, Window, prelude::*};

use super::SwitchField;
use crate::{SwitchColor, ToggleState, Tooltip, prelude::*};

impl Component for SwitchField {
    fn scope() -> ComponentScope {
        ComponentScope::Input
    }

    fn description() -> &'static str {
        "A field component that combines a label, description, and switch"
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        v_flex()
            .gap_6()
            .children(vec![
                example_group_with_title(
                    "States",
                    vec![
                        single_example(
                            "Unselected",
                            SwitchField::new(
                                "switch_field_unselected",
                                Some("Enable notifications"),
                                Some("Receive notifications when new messages arrive.".into()),
                                ToggleState::Unselected,
                                |_, _, _| {},
                            )
                            .into_any_element(),
                        ),
                        single_example(
                            "Selected",
                            SwitchField::new(
                                "switch_field_selected",
                                Some("Enable notifications"),
                                Some("Receive notifications when new messages arrive.".into()),
                                ToggleState::Selected,
                                |_, _, _| {},
                            )
                            .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "Colors",
                    vec![
                        single_example(
                            "Default",
                            SwitchField::new(
                                "switch_field_default",
                                Some("Default color"),
                                Some("This uses the default switch color.".into()),
                                ToggleState::Selected,
                                |_, _, _| {},
                            )
                            .into_any_element(),
                        ),
                        single_example(
                            "Accent",
                            SwitchField::new(
                                "switch_field_accent",
                                Some("Accent color"),
                                Some("This uses the accent color scheme.".into()),
                                ToggleState::Selected,
                                |_, _, _| {},
                            )
                            .color(SwitchColor::Accent)
                            .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "Disabled",
                    vec![single_example(
                        "Disabled",
                        SwitchField::new(
                            "switch_field_disabled",
                            Some("Disabled field"),
                            Some("This field is disabled and cannot be toggled.".into()),
                            ToggleState::Selected,
                            |_, _, _| {},
                        )
                        .disabled(true)
                        .into_any_element(),
                    )],
                ),
                example_group_with_title(
                    "No Description",
                    vec![single_example(
                        "No Description",
                        SwitchField::new(
                            "switch_field_disabled",
                            Some("Disabled field"),
                            None,
                            ToggleState::Selected,
                            |_, _, _| {},
                        )
                        .into_any_element(),
                    )],
                ),
                example_group_with_title(
                    "With Tooltip",
                    vec![
                        single_example(
                            "Tooltip with Description",
                            SwitchField::new(
                                "switch_field_tooltip_with_desc",
                                Some("Nice Feature"),
                                Some("Enable advanced configuration options.".into()),
                                ToggleState::Unselected,
                                |_, _, _| {},
                            )
                            .tooltip(Tooltip::text("This is content for this tooltip!"))
                            .into_any_element(),
                        ),
                        single_example(
                            "Tooltip without Description",
                            SwitchField::new(
                                "switch_field_tooltip_no_desc",
                                Some("Nice Feature"),
                                None,
                                ToggleState::Selected,
                                |_, _, _| {},
                            )
                            .tooltip(Tooltip::text("This is content for this tooltip!"))
                            .into_any_element(),
                        ),
                    ],
                ),
            ])
            .into_any_element()
    }
}
