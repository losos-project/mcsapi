//! Gallery examples of a thread in one worktree.

use super::super::{ThreadItem, ThreadItemWorktreeInfo, WorktreeKind};
use super::linked_worktree;
use crate::prelude::*;
use component::ComponentExample;

pub(super) fn worktree_examples(container: &dyn Fn() -> Div) -> Vec<ComponentExample> {
    let mut examples = metadata_examples(container);
    examples.extend(unusual_worktree_examples(container));
    examples
}

/// Rows with more and more of a worktree, a branch, changes and a time.
fn metadata_examples(container: &dyn Fn() -> Div) -> Vec<ComponentExample> {
    vec![
        single_example(
            "In Worktree",
            container()
                .child(
                    ThreadItem::new("ti-4", "Add line numbers option to FileEditBlock")
                        .icon(IconName::AiClaude)
                        .timestamp("2w")
                        .worktrees(vec![linked_worktree(
                            "link-agent-panel",
                            "link-agent-panel",
                            None,
                        )]),
                )
                .into_any_element(),
        ),
        single_example(
            "With Changes",
            container()
                .child(
                    ThreadItem::new("ti-5", "Managing user and project settings interactions")
                        .icon(IconName::AiClaude)
                        .timestamp("1mo")
                        .added(10)
                        .removed(3),
                )
                .into_any_element(),
        ),
        single_example(
            "Worktree + Changes + Timestamp",
            container()
                .child(
                    ThreadItem::new("ti-5b", "Full metadata example")
                        .icon(IconName::AiClaude)
                        .worktrees(vec![linked_worktree("my-project", "my-project", None)])
                        .added(42)
                        .removed(17)
                        .timestamp("3w"),
                )
                .into_any_element(),
        ),
        single_example(
            "Worktree + Branch + Changes + Timestamp",
            container()
                .child(
                    ThreadItem::new("ti-5c", "Full metadata with branch")
                        .icon(IconName::AiClaude)
                        .worktrees(vec![linked_worktree(
                            "my-project",
                            "/worktrees/my-project/zed",
                            Some("feature-branch"),
                        )])
                        .added(42)
                        .removed(17)
                        .timestamp("3w"),
                )
                .into_any_element(),
        ),
        single_example(
            "Long Branch + Changes (truncation)",
            container()
                .child(
                    ThreadItem::new("ti-5d", "Metadata overflow with long branch name")
                        .icon(IconName::AiClaude)
                        .worktrees(vec![linked_worktree(
                            "my-project",
                            "/worktrees/my-project/zed",
                            Some("fix-very-long-branch-name-here"),
                        )])
                        .added(108)
                        .removed(53)
                        .timestamp("2d"),
                )
                .into_any_element(),
        ),
    ]
}

/// Rows whose worktree is hidden, too long for the row, or found by a search.
fn unusual_worktree_examples(container: &dyn Fn() -> Div) -> Vec<ComponentExample> {
    vec![
        single_example(
            "Main Worktree (hidden) + Changes + Timestamp",
            container()
                .child(
                    ThreadItem::new("ti-5e", "Main worktree branch with diff stats")
                        .icon(IconName::ZedAgent)
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some("zed".into()),
                            full_path: "/projects/zed".into(),
                            highlight_positions: Vec::new(),
                            kind: WorktreeKind::Main,
                            branch_name: Some("sidebar-show-branch-name".into()),
                        }])
                        .added(23)
                        .removed(8)
                        .timestamp("5m"),
                )
                .into_any_element(),
        ),
        single_example(
            "Long Worktree Name (truncation)",
            container()
                .child(
                    ThreadItem::new("ti-5f", "Thread with a very long worktree name")
                        .icon(IconName::AiClaude)
                        .worktrees(vec![linked_worktree(
                            "very-long-worktree-name-that-should-truncate",
                            "/worktrees/very-long-worktree-name/zed",
                            None,
                        )])
                        .timestamp("1h"),
                )
                .into_any_element(),
        ),
        single_example(
            "Worktree with Search Highlights",
            container()
                .child(
                    ThreadItem::new("ti-5g", "Filtered thread with highlighted worktree")
                        .icon(IconName::AiClaude)
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some("jade-glen".into()),
                            full_path: "/worktrees/jade-glen/zed".into(),
                            highlight_positions: vec![0, 1, 2, 3],
                            kind: WorktreeKind::Linked,
                            branch_name: Some("fix-scrolling".into()),
                        }])
                        .timestamp("3d"),
                )
                .into_any_element(),
        ),
    ]
}
