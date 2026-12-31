//! Menus that are still being described.

use crate::{Entry, Item, Menu};

/// Puts [`Menu`]s together from the protocol's requests. An app can send
/// anything, so what it may ask for has limits.
#[derive(Clone, Debug, Default)]
pub struct Draft {
    done: Vec<Menu>,
    /// The menus not closed yet, the innermost last.
    open: Vec<Menu>,
    entries: usize,
}

/// What an app got wrong in describing its menus.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Mistake {
    /// An item outside a menu, or a menu not opened or not closed.
    #[error("the menus are not opened and closed in pairs")]
    Unbalanced,
    /// More than a menu can sensibly hold.
    #[error("the menus are too large")]
    TooLarge,
}

impl Draft {
    /// How many menus may be open in each other.
    const fn deepest() -> usize {
        8
    }

    /// How many lines all the menus may have.
    const fn longest() -> usize {
        4096
    }

    /// Starts a menu, inside the open one if there is one.
    ///
    /// # Errors
    /// The menus are nested too deeply, or there are too many.
    pub fn open(&mut self, label: String) -> Result<(), Mistake> {
        if self.open.len() == Self::deepest() {
            return Err(Mistake::TooLarge);
        }
        self.count()?;
        self.open.push(Menu {
            label,
            entries: Vec::new(),
        });
        Ok(())
    }

    /// Ends the menu that was started last.
    ///
    /// # Errors
    /// No menu is open.
    pub fn close(&mut self) -> Result<(), Mistake> {
        let menu = self.open.pop().ok_or(Mistake::Unbalanced)?;
        match self.open.last_mut() {
            Some(outer) => outer.entries.push(Entry::Menu(menu)),
            None => self.done.push(menu),
        }
        Ok(())
    }

    /// Adds an item to the open menu.
    ///
    /// # Errors
    /// No menu is open, or there are too many entries.
    pub fn item(&mut self, item: Item) -> Result<(), Mistake> {
        self.add(Entry::Item(item))
    }

    /// Adds a line to the open menu.
    ///
    /// # Errors
    /// No menu is open, or there are too many entries.
    pub fn separator(&mut self) -> Result<(), Mistake> {
        self.add(Entry::Separator)
    }

    /// The menus described so far. The draft is empty afterwards.
    ///
    /// # Errors
    /// A menu is still open.
    pub fn finish(&mut self) -> Result<Vec<Menu>, Mistake> {
        let draft = std::mem::take(self);
        if draft.open.is_empty() {
            Ok(draft.done)
        } else {
            Err(Mistake::Unbalanced)
        }
    }

    fn add(&mut self, entry: Entry) -> Result<(), Mistake> {
        self.count()?;
        let menu = self.open.last_mut().ok_or(Mistake::Unbalanced)?;
        menu.entries.push(entry);
        Ok(())
    }

    fn count(&mut self) -> Result<(), Mistake> {
        if self.entries == Self::longest() {
            return Err(Mistake::TooLarge);
        }
        self.entries += 1;
        Ok(())
    }
}
