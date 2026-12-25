//! The component preview of [`LabelLike`].

use gpui::FontWeight;

use super::{LabelLike, LabelSize, LineHeightStyle};
use crate::prelude::*;

impl Component for LabelLike {
    fn scope() -> ComponentScope {
        ComponentScope::Typography
    }

    fn name() -> &'static str {
        "LabelLike"
    }

    fn description() -> &'static str {
        "A flexible, customizable label-like component \
        that serves as a base for other label types."
    }

    fn preview(_window: &mut Window, cx: &mut App) -> AnyElement {
        v_flex()
                .gap_6()
                .children(vec![
                    example_group_with_title(
                        "Sizes",
                        vec![
                            single_example("Default", LabelLike::new().child("Default size").into_any_element()),
                            single_example("Large", LabelLike::new().size(LabelSize::Large).child("Large size").into_any_element()),
                            single_example("Small", LabelLike::new().size(LabelSize::Small).child("Small size").into_any_element()),
                            single_example("XSmall", LabelLike::new().size(LabelSize::XSmall).child("Extra small size").into_any_element()),
                        ],
                    ),
                    example_group_with_title(
                        "Styles",
                        vec![
                            single_example("Bold", LabelLike::new().weight(FontWeight::BOLD).child("Bold text").into_any_element()),
                            single_example("Italic", LabelLike::new().italic().child("Italic text").into_any_element()),
                            single_example("Underline", LabelLike::new().underline().child("Underlined text").into_any_element()),
                            single_example("Strikethrough", LabelLike::new().strikethrough().child("Strikethrough text").into_any_element()),
                            single_example("Inline Code", LabelLike::new().inline_code(cx).child("const value = 42;").into_any_element()),
                        ],
                    ),
                    example_group_with_title(
                        "Colors",
                        vec![
                            single_example("Default", LabelLike::new().child("Default color").into_any_element()),
                            single_example("Accent", LabelLike::new().color(Color::Accent).child("Accent color").into_any_element()),
                            single_example("Error", LabelLike::new().color(Color::Error).child("Error color").into_any_element()),
                            single_example("Alpha", LabelLike::new().alpha(0.5).child("50% opacity").into_any_element()),
                        ],
                    ),
                    example_group_with_title(
                        "Line Height",
                        vec![
                            single_example("Default", LabelLike::new().child("Default line height\nMulti-line text").into_any_element()),
                            single_example("UI Label", LabelLike::new().line_height_style(LineHeightStyle::UiLabel).child("UI label line height\nMulti-line text").into_any_element()),
                        ],
                    ),
                    example_group_with_title(
                        "Special Cases",
                        vec![
                            single_example("Single Line", LabelLike::new().single_line().child("This is a very long text that should be displayed in a single line").into_any_element()),
                            single_example("Truncate", LabelLike::new().truncate().child("This is a very long text that should be truncated with an ellipsis").into_any_element()),
                        ],
                    ),
                ])
                .into_any_element()
    }
}
