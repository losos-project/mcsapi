//! The icon at the start of a row, which gives way to the state of the thread.

use super::super::{AgentThreadStatus, ThreadItem};
use crate::{CommonAnimationExt, prelude::*};
use gpui::Stateful;

impl ThreadItem {
    pub(super) fn icon_container(&self) -> Stateful<Div> {
        h_flex()
            .id(format!("icon-{}", self.id))
            .size_4()
            .flex_none()
            .justify_center()
            .when(!self.layout.icon_visible, gpui::Styled::invisible)
    }

    pub(super) fn render_icon(&self) -> AnyElement {
        let icon_color = self.icon_color.unwrap_or(Color::Muted);
        let agent_icon = if let Some(icon_char) = self.icon_char.clone() {
            Label::new(icon_char)
                .size(LabelSize::Small)
                .color(icon_color)
                .into_any_element()
        } else if let Some(custom_svg) = self.custom_icon_from_external_svg.clone() {
            Icon::from_external_svg(custom_svg)
                .color(icon_color)
                .size(IconSize::Small)
                .into_any_element()
        } else {
            Icon::new(self.icon)
                .color(icon_color)
                .size(IconSize::Small)
                .into_any_element()
        };

        let status_icon = if self.status == AgentThreadStatus::Error {
            Some(
                Icon::new(IconName::Close)
                    .size(IconSize::Small)
                    .color(Color::Error),
            )
        } else if self.status == AgentThreadStatus::WaitingForConfirmation {
            Some(
                Icon::new(IconName::Warning)
                    .size(IconSize::XSmall)
                    .color(Color::Warning),
            )
        } else if self.thread.notified {
            Some(
                Icon::new(IconName::Circle)
                    .size(IconSize::Small)
                    .color(Color::Accent),
            )
        } else {
            None
        };

        if self.status == AgentThreadStatus::Running {
            self.icon_container()
                .child(
                    Icon::new(IconName::LoadCircle)
                        .size(IconSize::Small)
                        .color(Color::Muted)
                        .with_rotate_animation(2),
                )
                .into_any_element()
        } else if let Some(status_icon) = status_icon {
            self.icon_container().child(status_icon).into_any_element()
        } else {
            self.icon_container().child(agent_icon).into_any_element()
        }
    }
}

pub(super) fn render_status_tooltip(status: AgentThreadStatus) -> AnyElement {
    match status {
        AgentThreadStatus::Error => h_flex()
            .gap_1()
            .child(
                Icon::new(IconName::Close)
                    .size(IconSize::Small)
                    .color(Color::Error),
            )
            .child(Label::new("Thread has an Error"))
            .into_any_element(),
        AgentThreadStatus::WaitingForConfirmation => h_flex()
            .gap_1()
            .child(
                Icon::new(IconName::Warning)
                    .size(IconSize::Small)
                    .color(Color::Warning),
            )
            .child(Label::new("Waiting for Confirmation"))
            .into_any_element(),
        _ => gpui::Empty.into_any_element(),
    }
}
