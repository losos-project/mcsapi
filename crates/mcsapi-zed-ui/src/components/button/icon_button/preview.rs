//! The component gallery preview of [`IconButton`].

use super::super::button_like::{ButtonCommon, ButtonStyle};
use super::{IconButton, IconButtonShape};
use crate::{ElevationIndex, Indicator, TintColor, Tooltip, prelude::*};
use crate::{IconName, IconSize};
use component::ComponentExampleGroup;

impl Component for IconButton {
    fn scope() -> ComponentScope {
        ComponentScope::Input
    }

    fn sort_name() -> &'static str {
        "ButtonB"
    }

    fn description() -> &'static str {
        "A compact button that displays a single icon with an optional tooltip.\
        The most frequently used button in the Zed codebase."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        v_flex()
            .gap_6()
            .children(vec![
                Self::style_examples(),
                Self::shape_examples(),
                Self::size_examples(),
                Self::state_examples(),
                Self::color_examples(),
            ])
            .into_any_element()
    }
}

impl IconButton {
    fn filled(id: &'static str) -> Self {
        Self::new(id, IconName::Check)
            .style(ButtonStyle::Filled)
            .layer(ElevationIndex::Background)
    }

    fn style_examples() -> ComponentExampleGroup {
        example_group_with_title(
            "Icon Button Styles",
            vec![
                single_example(
                    "Default",
                    IconButton::new("default", IconName::Check)
                        .layer(ElevationIndex::Background)
                        .into_any_element(),
                ),
                single_example("Filled", Self::filled("filled").into_any_element()),
                single_example(
                    "Subtle",
                    IconButton::new("subtle", IconName::Check)
                        .layer(ElevationIndex::Background)
                        .style(ButtonStyle::Subtle)
                        .into_any_element(),
                ),
                single_example(
                    "Tinted",
                    IconButton::new("tinted", IconName::Check)
                        .layer(ElevationIndex::Background)
                        .style(ButtonStyle::Tinted(TintColor::Accent))
                        .into_any_element(),
                ),
                single_example(
                    "Transparent",
                    IconButton::new("transparent", IconName::Check)
                        .layer(ElevationIndex::Background)
                        .style(ButtonStyle::Transparent)
                        .into_any_element(),
                ),
            ],
        )
    }

    fn shape_examples() -> ComponentExampleGroup {
        example_group_with_title(
            "Icon Button Shapes",
            vec![
                single_example(
                    "Square",
                    Self::filled("square")
                        .shape(IconButtonShape::Square)
                        .into_any_element(),
                ),
                single_example(
                    "Wide",
                    Self::filled("wide")
                        .shape(IconButtonShape::Wide)
                        .into_any_element(),
                ),
            ],
        )
    }

    fn size_examples() -> ComponentExampleGroup {
        example_group_with_title(
            "Icon Button Sizes",
            vec![
                single_example(
                    "XSmall",
                    Self::filled("xsmall")
                        .icon_size(IconSize::XSmall)
                        .into_any_element(),
                ),
                single_example(
                    "Small",
                    Self::filled("small")
                        .icon_size(IconSize::Small)
                        .into_any_element(),
                ),
                single_example(
                    "Medium",
                    Self::filled("medium")
                        .icon_size(IconSize::Medium)
                        .into_any_element(),
                ),
                single_example(
                    "XLarge",
                    Self::filled("xlarge")
                        .icon_size(IconSize::XLarge)
                        .into_any_element(),
                ),
            ],
        )
    }

    fn state_examples() -> ComponentExampleGroup {
        example_group_with_title(
            "Special States",
            vec![
                single_example(
                    "Disabled",
                    Self::filled("disabled").disabled(true).into_any_element(),
                ),
                single_example(
                    "Selected",
                    Self::filled("selected")
                        .toggle_state(true)
                        .into_any_element(),
                ),
                single_example(
                    "With Indicator",
                    Self::filled("indicator")
                        .indicator(Indicator::dot().color(Color::Success))
                        .into_any_element(),
                ),
                single_example(
                    "With Tooltip",
                    Self::filled("tooltip")
                        .tooltip(Tooltip::text("As mentioned - with a tooltip"))
                        .into_any_element(),
                ),
            ],
        )
    }

    fn color_examples() -> ComponentExampleGroup {
        example_group_with_title(
            "Custom Colors",
            vec![
                single_example(
                    "Custom Icon Color",
                    Self::filled("custom_color")
                        .icon_color(Color::Accent)
                        .into_any_element(),
                ),
                single_example(
                    "With Alpha",
                    Self::filled("alpha").alpha(0.5).into_any_element(),
                ),
            ],
        )
    }
}
