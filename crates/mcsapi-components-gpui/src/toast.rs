//! Toasts: short messages in a corner of the window.

use std::time::Duration;

use gpui::{
    Anchor, AnchoredPositionMode, App, ElementId, FontWeight, Global, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Styled, Window, anchored, deferred, div, point, prelude::*, px,
};

use crate::Tokens;

/// One queued toast.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    /// Main line.
    pub title: SharedString,
    /// Optional second line.
    pub description: Option<SharedString>,
    /// How long the toast stays up.
    pub duration: Duration,
    id: u64,
}

#[derive(Default)]
struct ToastQueue {
    toasts: Vec<Toast>,
    next_id: u64,
}

impl Global for ToastQueue {}

fn dismiss(cx: &mut App, id: u64) {
    if let Some(queue) = cx.try_global::<ToastQueue>()
        && queue.toasts.iter().any(|toast| toast.id == id)
    {
        cx.global_mut::<ToastQueue>()
            .toasts
            .retain(|toast| toast.id != id);
        cx.refresh_windows();
    }
}

/// Queues a toast (shadcn's `toast()` from Sonner); [`Toaster`] draws it.
pub fn toast(cx: &mut App, title: impl Into<SharedString>, description: Option<SharedString>) {
    let queue = cx.default_global::<ToastQueue>();
    let id = queue.next_id;
    queue.next_id += 1;
    let duration = Duration::from_secs(4);
    queue.toasts.push(Toast {
        title: title.into(),
        description,
        duration,
        id,
    });
    cx.refresh_windows();
    let timer = cx.background_executor().timer(duration);
    cx.spawn(async move |cx| {
        timer.await;
        cx.update(|cx| dismiss(cx, id));
    })
    .detach();
}

/// The toasts currently queued, oldest first.
pub fn toasts(cx: &App) -> Vec<Toast> {
    cx.try_global::<ToastQueue>()
        .map(|queue| queue.toasts.clone())
        .unwrap_or_default()
}

/// shadcn's Toaster (Sonner): draws queued toasts in the bottom-right corner.
/// Add one to the root of the window.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Toaster;

impl RenderOnce for Toaster {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let queue = toasts(cx);
        if queue.is_empty() {
            return div().into_any_element();
        }
        let t = Tokens::get(cx);
        let viewport = window.viewport_size();
        deferred(
            anchored()
                .position_mode(AnchoredPositionMode::Window)
                .anchor(Anchor::BottomRight)
                .position(point(viewport.width - px(16.0), viewport.height - px(16.0)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .children(queue.into_iter().map(|toast| {
                            let id = toast.id;
                            div()
                                .id(ElementId::Integer(id))
                                .role(Role::Status)
                                .aria_label(toast.title.clone())
                                .occlude()
                                .w(px(320.0))
                                .p(px(16.0))
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .bg(t.background)
                                .border_1()
                                .border_color(t.border)
                                .rounded(t.card_radius())
                                .shadow_lg()
                                .cursor_pointer()
                                .text_size(px(14.0))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(t.foreground)
                                        .child(toast.title),
                                )
                                .children(toast.description.map(|description| {
                                    div().text_color(t.muted_foreground).child(description)
                                }))
                                .on_click(move |_, _, cx| dismiss(cx, id))
                        })),
                ),
        )
        .with_priority(20)
        .into_any_element()
    }
}
