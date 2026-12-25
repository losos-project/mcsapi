//! The component gallery preview of [`ToggleButtonGroup`].

mod filled;
mod outlined;

use super::{ButtonBuilder, ToggleButtonGroup, ToggleButtonSimple, ToggleButtonWithIcon};
use crate::{Tooltip, prelude::*};
use component::ComponentExampleGroup;
use filled::filled_variant;
use outlined::outlined_variant;

fn register_toggle_button_group() {
    component::register_component::<ToggleButtonGroup<ToggleButtonSimple>>();
}

component::__private::inventory::submit! {
    component::ComponentFn::new(register_toggle_button_group)
}

impl<T: ButtonBuilder, const COLS: usize, const ROWS: usize> Component
    for ToggleButtonGroup<T, COLS, ROWS>
{
    fn name() -> &'static str {
        "ToggleButtonGroup"
    }

    fn scope() -> ComponentScope {
        ComponentScope::Input
    }

    fn sort_name() -> &'static str {
        "ButtonG"
    }

    fn description() -> &'static str {
        "A grouped set of toggle buttons arranged in rows and columns, \
        where each button represents a mutually exclusive option in a segmented control."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        v_flex()
            .gap_6()
            .children(vec![transparent_variant()])
            .children(vec![outlined_variant()])
            .children(vec![filled_variant()])
            .children(vec![single_example(
                "With Tooltips",
                ToggleButtonGroup::single_row(
                    "with_tooltips",
                    [
                        ToggleButtonSimple::new("First", |_, _, _| {})
                            .tooltip(Tooltip::text("This is a tooltip. Hello!")),
                        ToggleButtonSimple::new("Second", |_, _, _| {})
                            .tooltip(Tooltip::text("This is a tooltip. Hey?")),
                        ToggleButtonSimple::new("Third", |_, _, _| {})
                            .tooltip(Tooltip::text("This is a tooltip. Get out of here now!")),
                    ],
                )
                .selected_index(1)
                .into_any_element(),
            )])
            .into_any_element()
    }
}

fn transparent_variant() -> ComponentExampleGroup {
    example_group_with_title(
        "Transparent Variant",
        vec![
            single_example(
                "Single Row Group",
                ToggleButtonGroup::single_row(
                    "single_row_test",
                    [
                        ToggleButtonSimple::new("First", |_, _, _| {}),
                        ToggleButtonSimple::new("Second", |_, _, _| {}),
                        ToggleButtonSimple::new("Third", |_, _, _| {}),
                    ],
                )
                .selected_index(1)
                .into_any_element(),
            ),
            single_example(
                "Single Row Group with icons",
                ToggleButtonGroup::single_row(
                    "single_row_test_icon",
                    [
                        ToggleButtonWithIcon::new("First", IconName::AiZed, |_, _, _| {}),
                        ToggleButtonWithIcon::new("Second", IconName::AiZed, |_, _, _| {}),
                        ToggleButtonWithIcon::new("Third", IconName::AiZed, |_, _, _| {}),
                    ],
                )
                .selected_index(1)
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
                .into_any_element(),
            ),
            single_example(
                "Multiple Row Group with Icons",
                ToggleButtonGroup::two_rows(
                    "multiple_row_test_icons",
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
                .into_any_element(),
            ),
        ],
    )
}
