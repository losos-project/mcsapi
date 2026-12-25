//! The component gallery preview of [`AiSettingItem`].

use super::{AiSettingItem, AiSettingItemSource, AiSettingItemStatus};
use crate::prelude::*;
use component::ComponentExample;

impl Component for AiSettingItem {
    fn scope() -> ComponentScope {
        ComponentScope::Agent
    }

    fn description() -> &'static str {
        "A reusable row used in AI-related configuration lists to display a \
        server or provider's name, source, current status, and associated actions."
    }

    fn preview(_window: &mut Window, cx: &mut App) -> AnyElement {
        let container = || {
            v_flex()
                .w_80()
                .p_2()
                .gap_2()
                .border_1()
                .border_color(cx.theme().colors().border_variant)
                .bg(cx.theme().colors().panel_background)
        };

        let mut examples = Self::server_examples(&container);
        examples.extend(Self::agent_examples(&container));
        examples.push(Self::error_example(&container));

        example_group(examples).vertical().into_any_element()
    }
}

impl AiSettingItem {
    fn small_muted_button(id: &'static str, icon: IconName) -> IconButton {
        IconButton::new(id, icon)
            .icon_size(IconSize::Small)
            .icon_color(Color::Muted)
    }

    fn server_examples(container: &dyn Fn() -> Div) -> Vec<ComponentExample> {
        vec![
            single_example(
                "MCP server with letter avatar (running)",
                container()
                    .child(
                        AiSettingItem::new(
                            "ext-mcp",
                            "Postgres",
                            AiSettingItemStatus::Running,
                            AiSettingItemSource::Extension,
                        )
                        .detail_label("3 tools")
                        .action(Self::small_muted_button("menu", IconName::Settings))
                        .action(Self::small_muted_button("toggle", IconName::Check)),
                    )
                    .into_any_element(),
            ),
            single_example(
                "MCP server (stopped)",
                container()
                    .child(AiSettingItem::new(
                        "custom-mcp",
                        "my-local-server",
                        AiSettingItemStatus::Stopped,
                        AiSettingItemSource::Custom,
                    ))
                    .into_any_element(),
            ),
            single_example(
                "MCP server (starting, animated)",
                container()
                    .child(AiSettingItem::new(
                        "starting-mcp",
                        "Context7",
                        AiSettingItemStatus::Starting,
                        AiSettingItemSource::Extension,
                    ))
                    .into_any_element(),
            ),
        ]
    }

    fn agent_examples(container: &dyn Fn() -> Div) -> Vec<ComponentExample> {
        vec![
            single_example(
                "Agent with icon (running)",
                container()
                    .child(
                        AiSettingItem::new(
                            "ext-agent",
                            "Claude Agent",
                            AiSettingItemStatus::Running,
                            AiSettingItemSource::Extension,
                        )
                        .icon(
                            Icon::new(IconName::AiClaude)
                                .size(IconSize::Small)
                                .color(Color::Muted),
                        )
                        .action(Self::small_muted_button("restart", IconName::RotateCw))
                        .action(Self::small_muted_button("delete", IconName::Trash)),
                    )
                    .into_any_element(),
            ),
            single_example(
                "Registry agent (starting, animated)",
                container()
                    .child(
                        AiSettingItem::new(
                            "reg-agent",
                            "Devin Agent",
                            AiSettingItemStatus::Starting,
                            AiSettingItemSource::Registry,
                        )
                        .icon(
                            Icon::new(IconName::ZedAssistant)
                                .size(IconSize::Small)
                                .color(Color::Muted),
                        ),
                    )
                    .into_any_element(),
            ),
        ]
    }

    fn error_example(container: &dyn Fn() -> Div) -> ComponentExample {
        single_example(
            "Error with details",
            container()
                .child(
                    AiSettingItem::new(
                        "error-mcp",
                        "Amplitude",
                        AiSettingItemStatus::Error,
                        AiSettingItemSource::Extension,
                    )
                    .details(
                        Self::error_details("Failed to connect: connection refused").child(
                            Button::new("logout", "Log Out")
                                .style(ButtonStyle::Outlined)
                                .label_size(LabelSize::Small),
                        ),
                    ),
                )
                .into_any_element(),
        )
    }

    fn error_details(message: &'static str) -> Div {
        h_flex()
            .py_1()
            .min_w_0()
            .w_full()
            .gap_2()
            .justify_between()
            .child(
                h_flex()
                    .pr_4()
                    .min_w_0()
                    .w_full()
                    .gap_2()
                    .child(
                        Icon::new(IconName::XCircle)
                            .size(IconSize::XSmall)
                            .color(Color::Error),
                    )
                    .child(
                        div().min_w_0().flex_1().child(
                            Label::new(message)
                                .color(Color::Muted)
                                .size(LabelSize::Small),
                        ),
                    ),
            )
    }
}
