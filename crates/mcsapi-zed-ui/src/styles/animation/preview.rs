//! The component preview of the animations.

use component::ComponentExample;
use gpui::{Hsla, Styled};

use crate::prelude::*;

// Don't use this directly, it only exists to show animation previews
#[derive(RegisterComponent)]
struct Animation {}

impl Component for Animation {
    fn scope() -> ComponentScope {
        ComponentScope::Utilities
    }

    fn description() -> &'static str {
        "Demonstrates various animation patterns and transitions available in the UI system."
    }

    fn preview(_window: &mut Window, cx: &mut App) -> AnyElement {
        v_flex()
            .gap_6()
            .children(vec![
                example_group_with_title("Animate In", Self::each_direction("", false, cx)).grow(),
                example_group_with_title(
                    "Fade and Animate In",
                    Self::each_direction("fade-", true, cx),
                )
                .grow(),
            ])
            .into_any_element()
    }
}

impl Animation {
    /// A square that comes in from each side of its box. The ids start with `id_prefix`.
    fn each_direction(id_prefix: &str, fade: bool, cx: &App) -> Vec<ComponentExample> {
        let container_size = 128.0;
        let element_size = 32.0;
        let offset = px(container_size / 2.0 - element_size / 2.0);

        let square = |side: &str, color: Hsla| {
            div()
                .id(SharedString::from(format!(
                    "{id_prefix}animate-in-from-{side}"
                )))
                .absolute()
                .size(px(element_size))
                .rounded_md()
                .bg(color)
        };
        let example = |title: &'static str, square: AnyElement| {
            let container = h_flex()
                .relative()
                .justify_center()
                .bg(cx.theme().colors().text.opacity(0.05))
                .border_1()
                .border_color(cx.theme().colors().border)
                .rounded_sm()
                .size(px(container_size))
                .child(square);
            single_example(title, container.into_any_element())
        };

        let from_bottom = square("bottom", gpui::red()).left(offset);
        let from_top = square("top", gpui::blue()).left(offset);
        let from_left = square("left", gpui::green()).top(offset);
        let from_right = square("right", gpui::yellow()).top(offset);
        vec![
            example(
                "From Bottom",
                from_bottom.animate_in_from_bottom(fade).into_any_element(),
            ),
            example(
                "From Top",
                from_top.animate_in_from_top(fade).into_any_element(),
            ),
            example(
                "From Left",
                from_left.animate_in_from_left(fade).into_any_element(),
            ),
            example(
                "From Right",
                from_right.animate_in_from_right(fade).into_any_element(),
            ),
        ]
    }
}
