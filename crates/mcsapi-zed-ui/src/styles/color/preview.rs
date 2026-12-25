//! The component preview of [`Color`].

use documented::DocumentedVariants;
use gpui::{App, IntoElement, ParentElement, Styled};

use super::Color;
use crate::{Label, LabelCommon, component_prelude::*, v_flex};

impl Component for Color {
    fn scope() -> ComponentScope {
        ComponentScope::Utilities
    }

    fn description() -> &'static str {
        Color::DOCS
    }

    fn preview(_window: &mut gpui::Window, _cx: &mut App) -> gpui::AnyElement {
        v_flex()
            .gap_6()
            .children(vec![
                example_group_with_title(
                    "Text Colors",
                    vec![
                        single_example(
                            "Default",
                            Label::new("Default text color")
                                .color(Color::Default)
                                .into_any_element(),
                        )
                        .description(Color::Default.get_variant_docs()),
                        single_example(
                            "Muted",
                            Label::new("Muted text color")
                                .color(Color::Muted)
                                .into_any_element(),
                        )
                        .description(Color::Muted.get_variant_docs()),
                        single_example(
                            "Accent",
                            Label::new("Accent text color")
                                .color(Color::Accent)
                                .into_any_element(),
                        )
                        .description(Color::Accent.get_variant_docs()),
                        single_example(
                            "Disabled",
                            Label::new("Disabled text color")
                                .color(Color::Disabled)
                                .into_any_element(),
                        )
                        .description(Color::Disabled.get_variant_docs()),
                    ],
                ),
                example_group_with_title(
                    "Status Colors",
                    vec![
                        single_example(
                            "Success",
                            Label::new("Success status")
                                .color(Color::Success)
                                .into_any_element(),
                        )
                        .description(Color::Success.get_variant_docs()),
                        single_example(
                            "Warning",
                            Label::new("Warning status")
                                .color(Color::Warning)
                                .into_any_element(),
                        )
                        .description(Color::Warning.get_variant_docs()),
                        single_example(
                            "Error",
                            Label::new("Error status")
                                .color(Color::Error)
                                .into_any_element(),
                        )
                        .description(Color::Error.get_variant_docs()),
                        single_example(
                            "Info",
                            Label::new("Info status")
                                .color(Color::Info)
                                .into_any_element(),
                        )
                        .description(Color::Info.get_variant_docs()),
                    ],
                ),
                example_group_with_title(
                    "Version Control Colors",
                    vec![
                        single_example(
                            "Created",
                            Label::new("Created item")
                                .color(Color::Created)
                                .into_any_element(),
                        )
                        .description(Color::Created.get_variant_docs()),
                        single_example(
                            "Modified",
                            Label::new("Modified item")
                                .color(Color::Modified)
                                .into_any_element(),
                        )
                        .description(Color::Modified.get_variant_docs()),
                        single_example(
                            "Deleted",
                            Label::new("Deleted item")
                                .color(Color::Deleted)
                                .into_any_element(),
                        )
                        .description(Color::Deleted.get_variant_docs()),
                        single_example(
                            "Conflict",
                            Label::new("Conflict item")
                                .color(Color::Conflict)
                                .into_any_element(),
                        )
                        .description(Color::Conflict.get_variant_docs()),
                    ],
                ),
            ])
            .into_any_element()
    }
}
