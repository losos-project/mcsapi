//! Menus that stay open after a choice and rebuild their rows.

use super::{AfterConfirm, ContextMenu, MenuContents};
use crate::prelude::*;
use gpui::{App, Entity, prelude::*};
use std::rc::Rc;

impl ContextMenu {
    /// Builds a [`ContextMenu`] that will stay open when making changes instead of closing after each confirmation.
    ///
    /// The main difference from [`ContextMenu::build`] is the type of the `builder`, as we need to be able to hold onto
    /// it to call it again.
    pub fn build_persistent(
        window: &mut Window,
        cx: &mut App,
        builder: impl Fn(Self, &mut Window, &mut Context<Self>) -> Self + 'static,
    ) -> Entity<Self> {
        cx.new(|cx| {
            let builder: MenuContents = Rc::new(builder);
            let menu = Self {
                builder: Some(builder.clone()),
                after_confirm: AfterConfirm::StayOpen,
                ..Self::new_inner(window, cx)
            };
            builder(menu, window, cx)
        })
    }

    /// Rebuilds the menu.
    ///
    /// This is used to refresh the menu entries when entries are toggled when the menu is configured with
    /// `keep_open_on_confirm = true`.
    ///
    /// This only works if the [`ContextMenu`] was constructed using [`ContextMenu::build_persistent`]. Otherwise it is
    /// a no-op.
    pub fn rebuild(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(builder) = self.builder.clone() else {
            return;
        };

        // The way we rebuild the menu is a bit of a hack.
        let focus_handle = cx.focus_handle();
        let on_blur = Self::cancel_on_blur(&focus_handle, window, cx);
        let empty_menu = Self {
            builder: Some(builder.clone()),
            spacing: self.spacing,
            ..Self::empty(focus_handle, on_blur, window)
        };
        let new_menu = builder(empty_menu, window, cx);

        self.items = new_menu.items;
        self.spacing = new_menu.spacing;

        cx.notify();
    }
}
