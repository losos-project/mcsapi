//! The filled toggle button groups in the gallery.

use super::super::{
    ToggleButtonGroup, ToggleButtonGroupStyle, ToggleButtonSimple, ToggleButtonWithIcon,
};
use crate::prelude::*;
use component::ComponentExampleGroup;

pub(super) fn filled_variant() -> ComponentExampleGroup {
    example_group_with_title(
        "Filled Variant",
        vec![
            single_example(
                "Single Row Group",
                ToggleButtonGroup::single_row(
                    "single_row_test_outline",
                    [
                        ToggleButtonSimple::new("First", |_, _, _| {}),
                        ToggleButtonSimple::new("Second", |_, _, _| {}),
                        ToggleButtonSimple::new("Third", |_, _, _| {}),
                    ],
                )
                .selected_index(2)
                .style(ToggleButtonGroupStyle::Filled)
                .into_any_element(),
            ),
            single_example(
                "Single Row Group with icons",
                ToggleButtonGroup::single_row(
                    "single_row_test_icon_outlined",
                    [
                        ToggleButtonWithIcon::new("First", IconName::AiZed, |_, _, _| {}),
                        ToggleButtonWithIcon::new("Second", IconName::AiZed, |_, _, _| {}),
                        ToggleButtonWithIcon::new("Third", IconName::AiZed, |_, _, _| {}),
                    ],
                )
                .selected_index(1)
                .style(ToggleButtonGroupStyle::Filled)
                .into_any_element(),
            ),
            single_example(
                "Multiple Row Group",
                ToggleButtonGroup::two_rows(
                    "multiple_row_test",
                    [
                        ToggleButtonSimple::new("First", |_, _, _| {}),
                        ToggleButtonSimple::new("Second", |_, _, _| {}),
                        ToggleButtonSimple::new("Third", |_, _, _| {}),
                    ],
                    [
                        ToggleButtonSimple::new("Fourth", |_, _, _| {}),
                        ToggleButtonSimple::new("Fifth", |_, _, _| {}),
                        ToggleButtonSimple::new("Sixth", |_, _, _| {}),
                    ],
                )
                .selected_index(3)
                .width(rems_from_px(100_f32))
                .style(ToggleButtonGroupStyle::Filled)
                .into_any_element(),
            ),
            single_example(
                "Multiple Row Group with Icons",
                ToggleButtonGroup::two_rows(
                    "multiple_row_test",
                    [
                        ToggleButtonWithIcon::new("First", IconName::AiZed, |_, _, _| {}),
                        ToggleButtonWithIcon::new("Second", IconName::AiZed, |_, _, _| {}),
                        ToggleButtonWithIcon::new("Third", IconName::AiZed, |_, _, _| {}),
                    ],
                    [
                        ToggleButtonWithIcon::new("Fourth", IconName::AiZed, |_, _, _| {}),
                        ToggleButtonWithIcon::new("Fifth", IconName::AiZed, |_, _, _| {}),
                        ToggleButtonWithIcon::new("Sixth", IconName::AiZed, |_, _, _| {}),
                    ],
                )
                .selected_index(3)
                .width(rems_from_px(100_f32))
                .style(ToggleButtonGroupStyle::Filled)
                .into_any_element(),
            ),
        ],
    )
}
