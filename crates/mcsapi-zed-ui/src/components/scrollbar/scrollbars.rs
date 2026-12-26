//! The settings that decide when scrollbars are shown.

use gpui::{App, Global};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// When to show the scrollbar in the editor.
///
/// Default: auto
#[derive(Copy, Clone, Debug, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShowScrollbar {
    /// Show the scrollbar if there's important information or
    /// follow the system's configured behavior.
    #[default]
    Auto,
    /// Match the system's configured behavior.
    System,
    /// Always show the scrollbar.
    Always,
    /// Never show the scrollbar.
    Never,
}

pub trait ScrollbarVisibility: 'static {
    fn visibility(&self, cx: &App) -> ShowScrollbar;
}

#[derive(Default)]
pub struct ScrollbarAutoHide(pub bool);

impl ScrollbarAutoHide {
    #[must_use]
    pub fn should_hide(&self) -> bool {
        self.0
    }
}

impl Global for ScrollbarAutoHide {}
