mod builder;
mod preview;
mod render;
#[cfg(test)]
mod tests;

use crate::handlers::{ClickHandler, HoverHandler};
use crate::prelude::*;
use gpui::{Hsla, SharedString};
use std::{path::PathBuf, sync::Arc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentThreadStatus {
    #[default]
    Completed,
    Running,
    WaitingForConfirmation,
    Error,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorktreeKind {
    #[default]
    Main,
    Linked,
}

#[derive(Clone, Default)]
pub struct ThreadItemWorktreeInfo {
    pub worktree_name: Option<SharedString>,
    pub branch_name: Option<SharedString>,
    pub full_path: SharedString,
    pub highlight_positions: Vec<usize>,
    pub kind: WorktreeKind,
}

/// What holds the row at the moment: the selection, the keyboard or the pointer.
#[derive(Default)]
struct RowState {
    selected: bool,
    focused: bool,
    hovered: bool,
}

/// How the row is laid out, whatever thread it shows.
struct RowLayout {
    icon_visible: bool,
    rounded: bool,
    is_truncated: bool,
}

/// What is special about the thread that the row shows.
#[derive(Default)]
struct ThreadTraits {
    notified: bool,
    is_remote: bool,
    archived: bool,
}

#[derive(IntoElement, RegisterComponent)]
pub struct ThreadItem {
    id: ElementId,
    icon: IconName,
    icon_char: Option<SharedString>,
    icon_color: Option<Color>,
    custom_icon_from_external_svg: Option<SharedString>,
    title: SharedString,
    title_slot: Option<AnyElement>,
    title_label_color: Option<Color>,
    title_generating: bool,
    highlight_positions: Vec<usize>,
    timestamp: SharedString,
    status: AgentThreadStatus,
    row: RowState,
    layout: RowLayout,
    thread: ThreadTraits,
    added: Option<usize>,
    removed: Option<usize>,
    project_paths: Option<Arc<[PathBuf]>>,
    project_name: Option<SharedString>,
    worktrees: Vec<ThreadItemWorktreeInfo>,
    on_click: Option<ClickHandler>,
    on_hover: HoverHandler,
    action_slot: Option<AnyElement>,
    base_bg: Option<Hsla>,
}

impl ThreadItem {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: IconName::ZedAgent,
            icon_char: None,
            icon_color: None,
            custom_icon_from_external_svg: None,
            title: title.into(),
            title_slot: None,
            title_label_color: None,
            title_generating: false,
            highlight_positions: Vec::new(),
            timestamp: "".into(),
            status: AgentThreadStatus::default(),
            row: RowState::default(),
            layout: RowLayout {
                icon_visible: true,
                rounded: false,
                is_truncated: true,
            },
            thread: ThreadTraits::default(),
            added: None,
            removed: None,
            project_paths: None,
            project_name: None,
            worktrees: Vec::new(),
            on_click: None,
            on_hover: Box::new(|_, _, _| {}),
            action_slot: None,
            base_bg: None,
        }
    }
}
