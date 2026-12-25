//! Gallery examples of a thread in one worktree.

use super::super::{ThreadItem, ThreadItemWorktreeInfo, WorktreeKind};
use crate::prelude::*;
use component::ComponentExample;

pub(super) fn worktree_examples(container: &dyn Fn() -> Div) -> Vec<ComponentExample> {
    vec![
        single_example(
            "In Worktree",
            container()
                .child(
                    ThreadItem::new("ti-4", "Add line numbers option to FileEditBlock")
                        .icon(IconName::AiClaude)
                        .timestamp("2w")
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some("link-agent-panel".into()),
                            full_path: "link-agent-panel".into(),
                            highlight_positions: Vec::new(),
                            kind: WorktreeKind::Linked,
                            branch_name: None,
                        }]),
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
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some("my-project".into()),
                            full_path: "my-project".into(),
                            highlight_positions: Vec::new(),
                            kind: WorktreeKind::Linked,
                            branch_name: None,
                        }])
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
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some("my-project".into()),
                            full_path: "/worktrees/my-project/zed".into(),
                            highlight_positions: Vec::new(),
                            kind: WorktreeKind::Linked,
                            branch_name: Some("feature-branch".into()),
                        }])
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
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some("my-project".into()),
                            full_path: "/worktrees/my-project/zed".into(),
                            highlight_positions: Vec::new(),
                            kind: WorktreeKind::Linked,
                            branch_name: Some("fix-very-long-branch-name-here".into()),
                        }])
                        .added(108)
                        .removed(53)
                        .timestamp("2d"),
                )
                .into_any_element(),
        ),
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
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some(
                                "very-long-worktree-name-that-should-truncate".into(),
                            ),
                            full_path: "/worktrees/very-long-worktree-name/zed".into(),
                            highlight_positions: Vec::new(),
                            kind: WorktreeKind::Linked,
                            branch_name: None,
                        }])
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
