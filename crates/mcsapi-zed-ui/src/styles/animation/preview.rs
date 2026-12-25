//! The component preview of the animations.

use gpui::Styled;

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
        let container_size = 128.0;
        let element_size = 32.0;
        let offset = container_size / 2.0 - element_size / 2.0;

        let container = || {
            h_flex()
                .relative()
                .justify_center()
                .bg(cx.theme().colors().text.opacity(0.05))
                .border_1()
                .border_color(cx.theme().colors().border)
                .rounded_sm()
        };

        v_flex()
            .gap_6()
            .children(vec![
                example_group_with_title(
                    "Animate In",
                    vec![
                        single_example(
                            "From Bottom",
                            container()
                                .size(px(container_size))
                                .child(
                                    div()
                                        .id("animate-in-from-bottom")
                                        .absolute()
                                        .size(px(element_size))
                                        .left(px(offset))
                                        .rounded_md()
                                        .bg(gpui::red())
                                        .animate_in_from_bottom(false),
                                )
                                .into_any_element(),
                        ),
                        single_example(
                            "From Top",
                            container()
                                .size(px(container_size))
                                .child(
                                    div()
                                        .id("animate-in-from-top")
                                        .absolute()
                                        .size(px(element_size))
                                        .left(px(offset))
                                        .rounded_md()
                                        .bg(gpui::blue())
                                        .animate_in_from_top(false),
                                )
                                .into_any_element(),
                        ),
                        single_example(
                            "From Left",
                            container()
                                .size(px(container_size))
                                .child(
                                    div()
                                        .id("animate-in-from-left")
                                        .absolute()
                                        .size(px(element_size))
                                        .top(px(offset))
                                        .rounded_md()
                                        .bg(gpui::green())
                                        .animate_in_from_left(false),
                                )
                                .into_any_element(),
                        ),
                        single_example(
                            "From Right",
                            container()
                                .size(px(container_size))
                                .child(
                                    div()
                                        .id("animate-in-from-right")
                                        .absolute()
                                        .size(px(element_size))
                                        .top(px(offset))
                                        .rounded_md()
                                        .bg(gpui::yellow())
                                        .animate_in_from_right(false),
                                )
                                .into_any_element(),
                        ),
                    ],
                )
                .grow(),
                example_group_with_title(
                    "Fade and Animate In",
                    vec![
                        single_example(
                            "From Bottom",
                            container()
                                .size(px(container_size))
                                .child(
                                    div()
                                        .id("fade-animate-in-from-bottom")
                                        .absolute()
                                        .size(px(element_size))
                                        .left(px(offset))
                                        .rounded_md()
                                        .bg(gpui::red())
                                        .animate_in_from_bottom(true),
                                )
                                .into_any_element(),
                        ),
                        single_example(
                            "From Top",
                            container()
                                .size(px(container_size))
                                .child(
                                    div()
                                        .id("fade-animate-in-from-top")
                                        .absolute()
                                        .size(px(element_size))
                                        .left(px(offset))
                                        .rounded_md()
                                        .bg(gpui::blue())
                                        .animate_in_from_top(true),
                                )
                                .into_any_element(),
                        ),
                        single_example(
                            "From Left",
                            container()
                                .size(px(container_size))
                                .child(
                                    div()
                                        .id("fade-animate-in-from-left")
                                        .absolute()
                                        .size(px(element_size))
                                        .top(px(offset))
                                        .rounded_md()
                                        .bg(gpui::green())
                                        .animate_in_from_left(true),
                                )
                                .into_any_element(),
                        ),
                        single_example(
                            "From Right",
                            container()
                                .size(px(container_size))
                                .child(
                                    div()
                                        .id("fade-animate-in-from-right")
                                        .absolute()
                                        .size(px(element_size))
                                        .top(px(offset))
                                        .rounded_md()
                                        .bg(gpui::yellow())
                                        .animate_in_from_right(true),
                                )
                                .into_any_element(),
                        ),
                    ],
                )
                .grow(),
            ])
            .into_any_element()
    }
}
