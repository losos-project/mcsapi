//! Widgets of the desktop shell.

use gpui::{Context, Div, ParentElement, Styled, Window, div};
use mcsapi::{Desktop, WindowId, WorkspaceId, widgets::gpui_workspace_bar};
use mcsapi_components_gpui::{Measure, Tokens, typography};

use super::{GalleryView, any, row, rows};

pub(super) fn sample_desktop(workspaces: u64) -> Desktop {
    let mut desktop = Desktop::new((1..=workspaces).filter_map(WorkspaceId::new))
        .expect("workspace IDs are distinct and nonzero");
    for window in (1..=3).filter_map(WindowId::new) {
        desktop.insert(window).expect("window IDs are distinct");
    }
    desktop
}

pub(super) fn workspace_bar(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    let theme = view.theme();
    let entity = cx.entity();
    let status = format!(
        "Workspace {} is active with {} windows.",
        view.desktop.active().id(),
        view.desktop.active().windows().len()
    );
    rows([
        row(
            t,
            "Interactive",
            [any(div()
                .flex()
                .flex_col()
                .gap(Measure::space(6.0))
                .child(gpui_workspace_bar(
                    &view.desktop,
                    &theme.palette,
                    move |id, _, cx| {
                        entity.update(cx, |view, cx| {
                            view.desktop
                                .switch_to(id)
                                .expect("the bar only offers existing workspaces");
                            cx.notify();
                        });
                    },
                ))
                .child(typography::muted(t, status)))],
        ),
        row(
            t,
            "One workspace",
            [any(gpui_workspace_bar(
                &sample_desktop(1),
                &theme.palette,
                |_, _, _| {},
            ))],
        ),
    ])
}
