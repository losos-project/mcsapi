//! Small native shell widgets with shared, restrained visual tokens.
//!
//! Inspired by React Bits' card emphasis, Aceternity's tabs, and shadcn/ui's
//! compact controls, not their implementations. No decorative motion is used.

use crate::theme::{Color, Palette};
use crate::{Desktop, WorkspaceId};

fn label(id: WorkspaceId, active: bool) -> String {
    if active {
        format!("Workspace {id} · active")
    } else {
        format!("Workspace {id}")
    }
}

/// Builds a GPUI workspace bar directly from an iterator of desktop workspaces.
///
/// The callback should update host state and request a redraw. GPUI controls
/// are focusable and support Enter/Space activation. The host is responsible
/// for application-level focus traversal and accessibility integration.
pub fn gpui_workspace_bar(
    desktop: &Desktop,
    palette: &Palette,
    on_select: impl Fn(WorkspaceId, &mut gpui::Window, &mut gpui::App) + Clone + 'static,
) -> impl gpui::IntoElement {
    use gpui::{
        InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, px, rgb,
    };

    let color = |c: Color| rgb(u32::from(c.r) << 16 | u32::from(c.g) << 8 | u32::from(c.b));
    div()
        .flex()
        .flex_wrap()
        .gap(px(6.0))
        .p(px(8.0))
        .bg(color(palette.background))
        .text_color(color(palette.foreground))
        .children(desktop.workspaces().map(|workspace| {
            let id = workspace.id();
            let active = id == desktop.active().id();
            let click = on_select.clone();
            let keyboard = on_select.clone();
            div()
                .id(("workspace", id.get()))
                .focusable()
                .px(px(12.0))
                .py(px(6.0))
                .min_h(px(32.0))
                .rounded(px(6.0))
                .bg(color(palette.surface))
                .border_1()
                .border_color(color(if active {
                    palette.accent
                } else {
                    palette.border
                }))
                .focus(|style| style.border_2().border_color(color(palette.foreground)))
                .child(label(id, active))
                .on_click(move |_, window, cx| click(id, window, cx))
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "enter" || event.keystroke.key == "space" {
                        keyboard(id, window, cx);
                        cx.stop_propagation();
                    }
                })
        }))
}
