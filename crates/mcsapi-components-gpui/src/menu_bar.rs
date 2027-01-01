//! The app's menus: in the desktop's top bar, or in the window without one.

use std::rc::Rc;

use gpui::{App, Context, ElementId, IntoElement, RenderOnce, Window, div, prelude::*, px};
use ui::{ButtonCommon as _, ButtonStyle, ContextMenu, EntryMark, PopoverMenu};

mod describe;
#[cfg(not(target_family = "wasm"))]
mod desktop;
mod keys;
mod menu;

use describe::{Described, Entry, Mark};
#[cfg(not(target_family = "wasm"))]
use desktop::Desktop;
pub use keys::bind_menu_keys;
pub use menu::{Menu, MenuItem};

/// The app's menus. Draw it at the top of the window on every render.
///
/// On a desktop with a global menu (`mcsapi_global_menu_v1`) the menus go
/// there and nothing is drawn; elsewhere they are a bar in the window. A
/// pick dispatches the item's action to what has the keyboard, so keys and
/// menus share their handlers, and an item shows the keys bound to it.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct MenuBar {
    menus: Vec<Menu>,
}

impl MenuBar {
    /// A bar of `menus`, as they are now.
    pub fn new(menus: impl IntoIterator<Item = impl Into<Menu>>) -> Self {
        Self {
            menus: menus.into_iter().map(Into::into).collect(),
        }
    }
}

impl RenderOnce for MenuBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let described = Described::new(self.menus, cx);
        #[cfg(not(target_family = "wasm"))]
        let Some(described) = Desktop::show(described, window, cx) else {
            return div();
        };
        let described = Rc::new(described);
        let bar = div().flex().flex_none().items_center().px(px(4.0));
        bar.children((0..described.menus.len()).map(|index| Self::button(&described, index)))
    }
}

impl MenuBar {
    /// The button that opens one of the menus.
    fn button(described: &Rc<Described>, index: usize) -> PopoverMenu<ContextMenu> {
        let label = described.menus[index].label.clone();
        let id = ElementId::from(("menu", index));
        let described = described.clone();
        PopoverMenu::new(id.clone())
            .trigger(ui::Button::new(id, label).style(ButtonStyle::Subtle))
            .menu(move |window, cx| {
                let described = described.clone();
                // A pick, and the keys an item shows, belong to what had the
                // keyboard before the menu took it.
                let focused = window.focused(cx);
                Some(ContextMenu::build(window, cx, move |menu, _, _| {
                    let menu = match focused {
                        Some(focused) => menu.context(focused),
                        None => menu,
                    };
                    Self::fill(menu, &described, &described.menus[index].entries)
                }))
            })
    }

    /// What ends an item with `mark`.
    const fn mark(mark: Mark) -> EntryMark {
        match mark {
            Mark::Switch(on) => EntryMark::Switch(on),
            Mark::Choice(chosen) => EntryMark::Choice(chosen),
        }
    }

    fn fill(mut menu: ContextMenu, described: &Rc<Described>, entries: &[Entry]) -> ContextMenu {
        for entry in entries {
            menu = match entry {
                Entry::Separator => menu.separator(),
                Entry::Menu(inner) => {
                    let (described, inner) = (described.clone(), inner.clone());
                    menu.submenu(
                        inner.label.clone(),
                        move |menu, _: &mut Window, _: &mut Context<ContextMenu>| {
                            Self::fill(menu, &described, &inner.entries)
                        },
                    )
                }
                Entry::Item(item) => match described.action(&item.id) {
                    Some(action) => menu.action_marked(
                        item.label.clone(),
                        action,
                        item.mark.map(Self::mark),
                        item.disabled,
                    ),
                    None => menu,
                },
            };
        }
        menu
    }
}
