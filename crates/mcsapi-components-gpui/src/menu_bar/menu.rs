//! What an app puts in its menus.

use gpui::{Action, SharedString};
use ui::{ContextMenu, EntryMark};

/// One of the app's menus, or one inside another.
#[must_use = "give it to a `MenuBar`"]
pub struct Menu {
    name: SharedString,
    items: Vec<MenuItem>,
    disabled: bool,
}

/// A line of a [`Menu`], and of a right-click menu.
#[must_use = "put it in a `Menu`"]
pub enum MenuItem {
    /// A line between groups of items.
    Separator,
    /// A menu that opens beside this one.
    Submenu(Menu),
    /// Something to pick.
    Action {
        /// What the person reads.
        name: SharedString,
        /// What a pick dispatches.
        action: Box<dyn Action>,
        /// The switch or the dot it ends with.
        mark: Option<EntryMark>,
        /// Shown, but cannot be picked.
        disabled: bool,
    },
}

impl Menu {
    /// An empty menu called `name`.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            items: Vec::new(),
            disabled: false,
        }
    }

    /// Puts `items` in it.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// Its name, what is in it, and whether nothing in it can be picked.
    pub(super) fn into_parts(self) -> (SharedString, Vec<MenuItem>, bool) {
        (self.name, self.items, self.disabled)
    }

    /// Whether nothing in it can be picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl MenuItem {
    /// An item that dispatches `action`.
    pub fn action(name: impl Into<SharedString>, action: impl Action) -> Self {
        Self::Action {
            name: name.into(),
            action: Box::new(action),
            mark: None,
            disabled: false,
        }
    }

    /// A line between groups of items.
    pub const fn separator() -> Self {
        Self::Separator
    }

    /// A menu that opens beside this one.
    pub const fn submenu(menu: Menu) -> Self {
        Self::Submenu(menu)
    }

    /// Ends an item that turns something on and off with a switch.
    pub fn switch(self, on: bool) -> Self {
        self.marked(EntryMark::Switch(on))
    }

    /// Ends an item that is one of several with a dot if it is the one
    /// `chosen`.
    pub fn choice(self, chosen: bool) -> Self {
        self.marked(EntryMark::Choice(chosen))
    }

    fn marked(mut self, new: EntryMark) -> Self {
        if let Self::Action { mark, .. } = &mut self {
            *mark = Some(new);
        }
        self
    }

    /// Whether it is shown but cannot be picked.
    pub fn disabled(mut self, off: bool) -> Self {
        match &mut self {
            Self::Action { disabled, .. } => *disabled = off,
            Self::Submenu(menu) => menu.disabled = off,
            Self::Separator => {}
        }
        self
    }

    /// Adds it to a menu of a window's own, such as a right-click menu. A
    /// menu inside a menu stays out: that is the menu bar's.
    #[must_use]
    pub fn add_to(self, menu: ContextMenu) -> ContextMenu {
        match self {
            Self::Separator => menu.separator(),
            Self::Submenu(_) => menu,
            Self::Action {
                name,
                action,
                mark,
                disabled,
            } => menu.action_marked(name, action, mark, disabled),
        }
    }
}

/// GPUI's own menus know only a check mark. One that is set becomes a switch
/// that is on; write [`MenuItem::switch`] or [`MenuItem::choice`] instead.
impl From<gpui::Menu> for Menu {
    fn from(menu: gpui::Menu) -> Self {
        Self {
            name: menu.name,
            items: menu.items.into_iter().filter_map(MenuItem::from).collect(),
            disabled: menu.disabled,
        }
    }
}

impl MenuItem {
    /// None for a menu only macOS has.
    fn from(item: gpui::MenuItem) -> Option<Self> {
        Some(match item {
            gpui::MenuItem::Separator => Self::Separator,
            gpui::MenuItem::Submenu(menu) => Self::Submenu(menu.into()),
            gpui::MenuItem::SystemMenu(_) => return None,
            gpui::MenuItem::Action {
                name,
                action,
                checked,
                disabled,
                ..
            } => Self::Action {
                name,
                action,
                mark: checked.then_some(EntryMark::Switch(true)),
                disabled,
            },
        })
    }
}
