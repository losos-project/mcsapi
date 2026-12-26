//! The setters of a [`ThreadItem`].

use super::{AgentThreadStatus, ThreadItem, ThreadItemWorktreeInfo};
use crate::prelude::*;
use gpui::{ClickEvent, Hsla, SharedString};
use std::{path::PathBuf, sync::Arc};

impl ThreadItem {
    #[must_use]
    pub fn timestamp(mut self, timestamp: impl Into<SharedString>) -> Self {
        self.timestamp = timestamp.into();
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// Renders the given character in place of the icon. Takes precedence over
    /// [`Self::icon`] and [`Self::custom_icon_from_external_svg`].
    #[must_use]
    pub fn icon_char(mut self, icon_char: impl Into<SharedString>) -> Self {
        self.icon_char = Some(icon_char.into());
        self
    }

    #[must_use]
    pub fn icon_color(mut self, color: Color) -> Self {
        self.icon_color = Some(color);
        self
    }

    #[must_use]
    pub fn icon_visible(mut self, visible: bool) -> Self {
        self.layout.icon_visible = visible;
        self
    }

    #[must_use]
    pub fn custom_icon_from_external_svg(mut self, svg: impl Into<SharedString>) -> Self {
        self.custom_icon_from_external_svg = Some(svg.into());
        self
    }

    #[must_use]
    pub fn notified(mut self, notified: bool) -> Self {
        self.thread.notified = notified;
        self
    }

    #[must_use]
    pub fn status(mut self, status: AgentThreadStatus) -> Self {
        self.status = status;
        self
    }

    #[must_use]
    pub fn title_generating(mut self, generating: bool) -> Self {
        self.title_generating = generating;
        self
    }

    #[must_use]
    pub fn title_label_color(mut self, color: Color) -> Self {
        self.title_label_color = Some(color);
        self
    }

    #[must_use]
    pub fn title_slot(mut self, element: impl IntoElement) -> Self {
        self.title_slot = Some(element.into_any_element());
        self
    }

    #[must_use]
    pub fn highlight_positions(mut self, positions: Vec<usize>) -> Self {
        self.highlight_positions = positions;
        self
    }

    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.row.selected = selected;
        self
    }

    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.row.focused = focused;
        self
    }

    #[must_use]
    pub fn added(mut self, added: usize) -> Self {
        self.added = Some(added);
        self
    }

    #[must_use]
    pub fn removed(mut self, removed: usize) -> Self {
        self.removed = Some(removed);
        self
    }

    #[must_use]
    pub fn project_paths(mut self, paths: Arc<[PathBuf]>) -> Self {
        self.project_paths = Some(paths);
        self
    }

    #[must_use]
    pub fn project_name(mut self, name: impl Into<SharedString>) -> Self {
        self.project_name = Some(name.into());
        self
    }

    #[must_use]
    pub fn worktrees(mut self, worktrees: Vec<ThreadItemWorktreeInfo>) -> Self {
        self.worktrees = worktrees;
        self
    }

    #[must_use]
    pub fn is_remote(mut self, is_remote: bool) -> Self {
        self.thread.is_remote = is_remote;
        self
    }

    #[must_use]
    pub fn archived(mut self, archived: bool) -> Self {
        self.thread.archived = archived;
        self
    }

    #[must_use]
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.row.hovered = hovered;
        self
    }

    #[must_use]
    pub fn rounded(mut self, rounded: bool) -> Self {
        self.layout.rounded = rounded;
        self
    }

    #[must_use]
    pub fn is_truncated(mut self, is_truncated: bool) -> Self {
        self.layout.is_truncated = is_truncated;
        self
    }

    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    #[must_use]
    pub fn on_hover(mut self, on_hover: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Box::new(on_hover);
        self
    }

    #[must_use]
    pub fn action_slot(mut self, element: impl IntoElement) -> Self {
        self.action_slot = Some(element.into_any_element());
        self
    }

    #[must_use]
    pub fn base_bg(mut self, color: Hsla) -> Self {
        self.base_bg = Some(color);
        self
    }
}
