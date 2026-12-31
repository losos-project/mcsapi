//! GPUI's menus as the desktop and the bar in the window take them.

use std::collections::HashMap;

use gpui::{Action, App, KeybindingKeystroke, MenuItem};
pub(super) use mcsapi_global_menu::{Entry, Item, Menu};

/// The menus and what their items do.
pub(super) struct Described {
    pub(super) menus: Vec<Menu>,
    /// By the ID of the item.
    actions: HashMap<String, Box<dyn Action>>,
}

impl Described {
    pub(super) fn new(menus: Vec<gpui::Menu>, cx: &App) -> Self {
        let mut described = Self {
            menus: Vec::new(),
            actions: HashMap::new(),
        };
        for menu in menus {
            let menu = described.menu(menu, false, cx);
            described.menus.push(menu);
        }
        described
    }

    /// What the item `id` does.
    pub(super) fn action(&self, id: &str) -> Option<Box<dyn Action>> {
        Some(self.actions.get(id)?.boxed_clone())
    }

    /// Nothing in a menu that is disabled can be picked.
    fn menu(&mut self, menu: gpui::Menu, disabled: bool, cx: &App) -> Menu {
        let disabled = disabled || menu.disabled;
        let entries = menu.items.into_iter();
        Menu {
            label: menu.name.to_string(),
            entries: entries
                .filter_map(|entry| self.entry(entry, disabled, cx))
                .collect(),
        }
    }

    fn entry(&mut self, entry: MenuItem, within_disabled: bool, cx: &App) -> Option<Entry> {
        Some(match entry {
            MenuItem::Separator => Entry::Separator,
            MenuItem::Submenu(menu) => Entry::Menu(self.menu(menu, within_disabled, cx)),
            // Only macOS has these.
            MenuItem::SystemMenu(_) => return None,
            MenuItem::Action {
                name,
                action,
                checked,
                disabled,
                ..
            } => Entry::Item(Item {
                label: name.to_string(),
                shortcut: Self::shortcut(&*action, cx),
                disabled: disabled || within_disabled,
                checked: checked.then_some(true),
                id: self.remember(action),
            }),
        })
    }

    /// Names an action: by its own name, and a number if an item before has
    /// that name, as with one action for several apps to open a file with.
    fn remember(&mut self, action: Box<dyn Action>) -> String {
        let name = action.name();
        let mut id = name.to_owned();
        let mut number = 1;
        while self.actions.contains_key(&id) {
            number += 1;
            id = format!("{name} {number}");
        }
        self.actions.insert(id.clone(), action);
        id
    }

    /// The keys bound to `action`, the ones bound last if there are more.
    fn shortcut(action: &dyn Action, cx: &App) -> Option<String> {
        let keymap = cx.key_bindings();
        let keymap = keymap.borrow();
        let binding = keymap.bindings_for_action(action).next_back()?;
        let keys: Vec<String> = binding.keystrokes().iter().map(Self::keys).collect();
        Some(keys.join(" "))
    }

    /// Keys pressed together: `Ctrl+Shift+N`.
    fn keys(keystroke: &KeybindingKeystroke) -> String {
        let held = keystroke.modifiers();
        let held = [
            (held.control, "Ctrl"),
            (held.alt, "Alt"),
            (held.shift, "Shift"),
            (held.platform, "Super"),
        ];
        let mut names: Vec<String> = held
            .iter()
            .filter(|(held, _)| *held)
            .map(|(_, name)| (*name).to_owned())
            .collect();
        let mut key = keystroke.key().chars();
        let first = key.next().into_iter().flat_map(char::to_uppercase);
        names.push(first.chain(key).collect());
        names.join("+")
    }
}

#[cfg(test)]
mod tests {
    use gpui::{KeyBinding, TestAppContext, actions};

    use super::*;

    actions!(menu_bar_test, [New, Hidden]);

    fn items(menu: &Menu) -> Vec<&Item> {
        let items = menu.entries.iter().filter_map(|entry| match entry {
            Entry::Item(item) => Some(item),
            Entry::Menu(_) | Entry::Separator => None,
        });
        items.collect()
    }

    #[gpui::test]
    fn an_item_has_its_keys_and_its_action(cx: &mut TestAppContext) {
        let described = cx.update(|cx| {
            cx.bind_keys([KeyBinding::new("ctrl-shift-n", New, None)]);
            let file = gpui::Menu::new("File").items([
                MenuItem::action("New folder", New),
                MenuItem::separator(),
                MenuItem::action("Again", New),
                MenuItem::action("Hidden files", Hidden).checked(true),
            ]);
            Described::new(vec![file], cx)
        });
        let items = items(&described.menus[0]);
        assert_eq!(items[0].shortcut.as_deref(), Some("Ctrl+Shift+N"));
        assert_eq!(items[0].checked, None);
        assert_ne!(items[0].id, items[1].id, "each can be told apart");
        assert_eq!((items[2].checked, &items[2].shortcut), (Some(true), &None));
        let again = described.action(&items[1].id).unwrap();
        assert!(again.partial_eq(&New));
        assert!(described.action("unknown").is_none());
    }

    #[gpui::test]
    fn nothing_in_a_disabled_menu_can_be_picked(cx: &mut TestAppContext) {
        let file = gpui::Menu::new("File")
            .items([MenuItem::action("New folder", New)])
            .disabled(true);
        let described = cx.update(|cx| Described::new(vec![file], cx));
        assert!(items(&described.menus[0])[0].disabled);
    }
}
