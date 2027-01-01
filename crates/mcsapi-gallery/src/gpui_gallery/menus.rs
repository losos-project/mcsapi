//! The Menu Bar specimen.

use gpui::{Context, Div, InteractiveElement, ParentElement, Styled, Window, actions, div, px};
use mcsapi_components_gpui::{Measure, Menu, MenuBar, MenuItem, Tokens, typography};

use super::GalleryView;

actions!(gallery, [NewNote, Grid, Turn]);

/// What the menus did last.
#[derive(Default)]
struct Picked {
    notes: usize,
    grid: bool,
    newest_first: bool,
}

pub(super) fn menu_bar(
    _: &mut GalleryView,
    t: &Tokens,
    window: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    let picked = window.use_keyed_state("menu-bar-picked", cx, |_, _| Picked::default());
    // A pick goes to what has the keyboard, so the specimen takes it when it
    // is shown and when it is clicked.
    let focus = window
        .use_keyed_state("menu-bar-focus", cx, |window, cx| {
            let focus = cx.focus_handle();
            if window.focused(cx).is_none() {
                window.focus(&focus, cx);
            }
            focus
        })
        .read(cx)
        .clone();
    let Picked {
        notes,
        grid,
        newest_first,
    } = *picked.read(cx);
    let menus = [
        Menu::new("File").items([
            MenuItem::action("New note", NewNote),
            MenuItem::separator(),
            MenuItem::action("Print", NewNote).disabled(true),
        ]),
        Menu::new("View").items([
            MenuItem::action("Grid", Grid).switch(grid),
            MenuItem::separator(),
            MenuItem::action("Newest first", Turn).choice(newest_first),
            MenuItem::action("Oldest first", Turn).choice(!newest_first),
        ]),
    ];
    let (made, turned) = (picked.clone(), picked.clone());
    div()
        .w(px(420.0))
        .flex()
        .flex_col()
        .gap(Measure::space(8.0))
        .track_focus(&focus)
        .capture_any_mouse_down(move |_, window, cx| window.focus(&focus, cx))
        .on_action(move |_: &NewNote, _, cx| {
            made.update(cx, |picked, cx| {
                picked.notes += 1;
                cx.notify();
            });
        })
        .on_action(move |_: &Grid, _, cx| {
            picked.update(cx, |picked, cx| {
                picked.grid = !picked.grid;
                cx.notify();
            });
        })
        .on_action(move |_: &Turn, _, cx| {
            turned.update(cx, |picked, cx| {
                picked.newest_first = !picked.newest_first;
                cx.notify();
            });
        })
        .child(MenuBar::new(menus))
        .child(typography::muted(
            t,
            format!("Notes: {notes}. Grid: {}.", if grid { "on" } else { "off" }),
        ))
}
