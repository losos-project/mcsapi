//! The second line of a row: project, worktrees, changes and time.

use super::super::{ThreadItem, ThreadItemWorktreeInfo, WorktreeKind};
use crate::{DiffStat, HighlightedLabel, prelude::*};
use itertools::Itertools as _;
use std::mem;

impl ThreadItem {
    /// Returns `None` when the thread has nothing to show there.
    pub(super) fn render_metadata(&mut self, separator_color: Color, cx: &App) -> Option<Div> {
        let dot_separator = || {
            Label::new("•")
                .size(LabelSize::Small)
                .color(separator_color)
        };
        let has_diff_stats = self.added.is_some() || self.removed.is_some();
        let diff_stat_id = self.id.clone();
        let added_count = self.added.unwrap_or(0);
        let removed_count = self.removed.unwrap_or(0);

        let project_paths = self.project_paths.as_ref().and_then(|paths| {
            let paths_str = paths
                .as_ref()
                .iter()
                .filter_map(|p| p.file_name())
                .filter_map(|name| name.to_str())
                .join(", ");
            if paths_str.is_empty() {
                None
            } else {
                Some(paths_str)
            }
        });

        let has_project_name = self.project_name.is_some();
        let has_project_paths = project_paths.is_some();
        let has_timestamp = !self.timestamp.is_empty();
        let timestamp = self.timestamp.clone();

        let linked_worktrees: Vec<ThreadItemWorktreeInfo> = mem::take(&mut self.worktrees)
            .into_iter()
            .filter(|wt| wt.kind == WorktreeKind::Linked)
            .filter(|wt| wt.worktree_name.is_some() || wt.branch_name.is_some())
            .collect();

        let has_worktree = !linked_worktrees.is_empty();

        let has_metadata = has_project_name
            || has_project_paths
            || has_worktree
            || has_diff_stats
            || has_timestamp;

        if !has_metadata {
            return None;
        }

        Some(
            h_flex()
                .gap_1p5()
                .child(self.icon_container()) // Icon Spacing
                .when(self.archived, |this| {
                    this.child(
                        Icon::new(IconName::Archive)
                            .size(IconSize::XSmall)
                            .color(Color::Custom(cx.theme().colors().icon_muted.opacity(0.5))),
                    )
                })
                .when(
                    has_project_name || has_project_paths || has_worktree,
                    |this| {
                        this.when_some(self.project_name.clone(), |this, name| {
                            this.child(Label::new(name).size(LabelSize::Small).color(Color::Muted))
                        })
                        .when(
                            has_project_name && (has_project_paths || has_worktree),
                            |this| this.child(dot_separator()),
                        )
                        .when_some(project_paths, |this, paths| {
                            this.child(Label::new(paths).size(LabelSize::Small).color(Color::Muted))
                        })
                        .when(has_project_paths && has_worktree, |this| {
                            this.child(dot_separator())
                        })
                        .children(
                            linked_worktrees
                                .into_iter()
                                .map(|wt| render_worktree(wt, separator_color)),
                        )
                    },
                )
                .when(
                    (has_project_name || has_project_paths || has_worktree)
                        && (has_diff_stats || has_timestamp),
                    |this| this.child(dot_separator()),
                )
                .when(has_diff_stats, |this| {
                    this.child(DiffStat::new(diff_stat_id, added_count, removed_count))
                })
                .when(has_diff_stats && has_timestamp, |this| {
                    this.child(dot_separator())
                })
                .when(has_timestamp, |this| {
                    this.child(
                        Label::new(timestamp.clone())
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    )
                }),
        )
    }
}

fn render_worktree(wt: ThreadItemWorktreeInfo, separator_color: Color) -> Div {
    let worktree_label = wt.worktree_name.clone().map(|name| {
        if wt.highlight_positions.is_empty() {
            Label::new(name)
                .size(LabelSize::Small)
                .color(Color::Muted)
                .truncate()
                .into_any_element()
        } else {
            HighlightedLabel::new(name, wt.highlight_positions.clone())
                .size(LabelSize::Small)
                .color(Color::Muted)
                .truncate()
                .into_any_element()
        }
    });

    // When only the branch is shown, lead with a branch icon;
    // otherwise keep the worktree icon (which "covers" both the
    // worktree and any accompanying branch).
    let chip_icon = if wt.worktree_name.is_none() && wt.branch_name.is_some() {
        IconName::GitBranch
    } else {
        IconName::GitWorktree
    };

    let branch_label = wt.branch_name.map(|branch| {
        Label::new(branch)
            .size(LabelSize::Small)
            .color(Color::Muted)
            .truncate()
            .into_any_element()
    });

    let show_separator = worktree_label.is_some() && branch_label.is_some();

    h_flex()
        .min_w_0()
        .gap_0p5()
        .child(
            Icon::new(chip_icon)
                .size(IconSize::XSmall)
                .color(Color::Muted),
        )
        .when_some(worktree_label, |this, label| this.child(label))
        .when(show_separator, |this| {
            this.child(
                Label::new("/")
                    .size(LabelSize::Small)
                    .color(separator_color)
                    .flex_shrink_0(),
            )
        })
        .when_some(branch_label, |this, label| this.child(label))
}
