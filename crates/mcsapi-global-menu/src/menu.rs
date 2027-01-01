//! What a menu holds.

/// A menu: "File" in the bar, or one inside another menu.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Menu {
    /// What the person reads.
    pub label: String,
    /// What it holds, from top to bottom.
    pub entries: Vec<Entry>,
}

/// One line of a [`Menu`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Entry {
    /// Something to pick.
    Item(Item),
    /// A menu that opens beside this one.
    Menu(Menu),
    /// A line between groups of items.
    Separator,
}

/// Something a person can pick from a [`Menu`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Item {
    /// What the app knows it by. The person never sees it.
    pub id: String,
    /// What the person reads.
    pub label: String,
    /// The keys that do the same, as text to show: `Ctrl+C`.
    pub shortcut: Option<String>,
    /// Shown, but cannot be picked.
    pub disabled: bool,
    /// What it shows, for an item that sets something.
    pub mark: Option<Mark>,
}

/// What an [`Item`] that sets something shows. None has a check mark.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mark {
    /// Turns something on and off.
    Switch(bool),
    /// One of several, of which one is chosen.
    Choice(bool),
}

impl Mark {
    /// Whether it is on, or the one chosen.
    #[must_use]
    pub const fn is_on(self) -> bool {
        match self {
            Self::Switch(on) | Self::Choice(on) => on,
        }
    }
}

impl Menu {
    /// Whether an item `id` in here can be picked.
    #[must_use]
    pub fn offers(&self, id: &str) -> bool {
        self.entries.iter().any(|entry| match entry {
            Entry::Item(item) => item.id == id && !item.disabled,
            Entry::Menu(menu) => menu.offers(id),
            Entry::Separator => false,
        })
    }
}
