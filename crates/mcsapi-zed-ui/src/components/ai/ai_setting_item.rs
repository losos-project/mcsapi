mod preview;
mod status;

pub use status::*;

use crate::{IconDecoration, IconDecorationKind, Tooltip, prelude::*};
use gpui::{Animation, AnimationExt, SharedString, pulsating_between};
use std::time::Duration;

/// A reusable setting item row for AI-related configuration lists.
#[derive(IntoElement, RegisterComponent)]
pub struct AiSettingItem {
    id: ElementId,
    status: AiSettingItemStatus,
    source: AiSettingItemSource,
    icon: Option<AnyElement>,
    label: SharedString,
    detail_label: Option<SharedString>,
    actions: Vec<AnyElement>,
    details: Option<AnyElement>,
}

impl AiSettingItem {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        status: AiSettingItemStatus,
        source: AiSettingItemSource,
    ) -> Self {
        Self {
            id: id.into(),
            status,
            source,
            icon: None,
            label: label.into(),
            detail_label: None,
            actions: Vec::new(),
            details: None,
        }
    }

    #[must_use]
    pub fn icon(mut self, element: impl IntoElement) -> Self {
        self.icon = Some(element.into_any_element());
        self
    }

    #[must_use]
    pub fn detail_label(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail_label = Some(detail.into());
        self
    }

    #[must_use]
    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }

    #[must_use]
    pub fn details(mut self, element: impl IntoElement) -> Self {
        self.details = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for AiSettingItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            status,
            source,
            icon,
            label,
            detail_label,
            actions,
            details,
        } = self;

        let source_id = format!("source-{id}");
        let icon_id = format!("icon-{id}");
        let status_tooltip = status.tooltip_text();
        let source_tooltip = source.tooltip_text(&label);

        let icon_element = icon.unwrap_or_else(|| {
            let letter = label.chars().next().unwrap_or('?').to_ascii_uppercase();

            h_flex()
                .size_5()
                .flex_none()
                .justify_center()
                .rounded_sm()
                .border_1()
                .border_color(cx.theme().colors().border_variant)
                .bg(cx.theme().colors().element_active.opacity(0.2))
                .child(
                    Label::new(SharedString::from(letter.to_string()))
                        .size(LabelSize::Small)
                        .color(Color::Muted)
                        .buffer_font(cx),
                )
                .into_any_element()
        });

        let icon_child = if status.is_animated() {
            div()
                .child(icon_element)
                .with_animation(
                    format!("icon-pulse-{id}"),
                    Animation::new(Duration::from_secs(2))
                        .repeat()
                        .with_easing(pulsating_between(0.4, 0.8)),
                    gpui::Styled::opacity,
                )
                .into_any_element()
        } else {
            icon_element.into_any_element()
        };

        let icon_container = div()
            .id(icon_id)
            .relative()
            .flex_none()
            .tooltip(Tooltip::text(status_tooltip))
            .child(icon_child)
            .when_some(status.indicator_color(), |this, color| {
                this.child(
                    IconDecoration::new(
                        IconDecorationKind::Dot,
                        cx.theme().colors().panel_background,
                        cx,
                    )
                    .size(px(12.))
                    .color(color.color(cx))
                    .position(gpui::Point {
                        x: px(-3.),
                        y: px(-3.),
                    }),
                )
            });

        v_flex()
            .id(id)
            .min_w_0()
            .py_2()
            .child(
                h_flex()
                    .min_w_0()
                    .w_full()
                    .gap_1p5()
                    .justify_between()
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1p5()
                            .child(icon_container)
                            .child(Label::new(label).flex_shrink_0().truncate())
                            .child(
                                div()
                                    .id(source_id)
                                    .min_w_0()
                                    .flex_none()
                                    .tooltip(Tooltip::text(source_tooltip))
                                    .child(
                                        Icon::new(source.icon_name())
                                            .size(IconSize::Small)
                                            .color(Color::Muted),
                                    ),
                            )
                            .when_some(detail_label, |this, detail| {
                                this.child(
                                    Label::new(detail)
                                        .color(Color::Muted)
                                        .size(LabelSize::Small),
                                )
                            }),
                    )
                    .when(!actions.is_empty(), |this| {
                        this.child(h_flex().gap_0p5().flex_none().children(actions))
                    }),
            )
            .children(details)
    }
}
