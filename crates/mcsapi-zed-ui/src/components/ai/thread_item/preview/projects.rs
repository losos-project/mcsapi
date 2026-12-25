//! Gallery examples of a thread with several worktrees or with project details.

use super::super::{ThreadItem, ThreadItemWorktreeInfo, WorktreeKind};
use crate::prelude::*;
use component::ComponentExample;
use std::{path::PathBuf, sync::Arc};

pub(super) fn project_examples(container: &dyn Fn() -> Div) -> Vec<ComponentExample> {
    vec![
        single_example(
            "Multiple Worktrees (no branches)",
            container()
                .child(
                    ThreadItem::new("ti-5h", "Thread spanning multiple worktrees")
                        .icon(IconName::AiClaude)
                        .worktrees(vec![
                            ThreadItemWorktreeInfo {
                                worktree_name: Some("jade-glen".into()),
                                full_path: "/worktrees/jade-glen/zed".into(),
                                highlight_positions: Vec::new(),
                                kind: WorktreeKind::Linked,
                                branch_name: None,
                            },
                            ThreadItemWorktreeInfo {
                                worktree_name: Some("fawn-otter".into()),
                                full_path: "/worktrees/fawn-otter/zed-slides".into(),
                                highlight_positions: Vec::new(),
                                kind: WorktreeKind::Linked,
                                branch_name: None,
                            },
                        ])
                        .timestamp("2h"),
                )
                .into_any_element(),
        ),
        single_example(
            "Multiple Worktrees with Branches",
            container()
                .child(
                    ThreadItem::new("ti-5i", "Multi-root with per-worktree branches")
                        .icon(IconName::ZedAgent)
                        .worktrees(vec![
                            ThreadItemWorktreeInfo {
                                worktree_name: Some("jade-glen".into()),
                                full_path: "/worktrees/jade-glen/zed".into(),
                                highlight_positions: Vec::new(),
                                kind: WorktreeKind::Linked,
                                branch_name: Some("fix".into()),
                            },
                            ThreadItemWorktreeInfo {
                                worktree_name: Some("fawn-otter".into()),
                                full_path: "/worktrees/fawn-otter/zed-slides".into(),
                                highlight_positions: Vec::new(),
                                kind: WorktreeKind::Linked,
                                branch_name: Some("main".into()),
                            },
                        ])
                        .timestamp("15m"),
                )
                .into_any_element(),
        ),
        single_example(
            "Project Name + Worktree + Branch",
            container()
                .child(
                    ThreadItem::new("ti-5j", "Thread with project context")
                        .icon(IconName::AiClaude)
                        .project_name("my-remote-server")
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some("jade-glen".into()),
                            full_path: "/worktrees/jade-glen/zed".into(),
                            highlight_positions: Vec::new(),
                            kind: WorktreeKind::Linked,
                            branch_name: Some("feature-branch".into()),
                        }])
                        .timestamp("1d"),
                )
                .into_any_element(),
        ),
        single_example(
            "Project Paths + Worktree (archive view)",
            container()
                .child(
                    ThreadItem::new("ti-5k", "Archived thread with folder paths")
                        .icon(IconName::AiClaude)
                        .project_paths(Arc::from(vec![
                            PathBuf::from("/projects/zed"),
                            PathBuf::from("/projects/zed-slides"),
                        ]))
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some("jade-glen".into()),
                            full_path: "/worktrees/jade-glen/zed".into(),
                            highlight_positions: Vec::new(),
                            kind: WorktreeKind::Linked,
                            branch_name: Some("feature".into()),
                        }])
                        .timestamp("2mo"),
                )
                .into_any_element(),
        ),
        single_example(
            "All Metadata",
            container()
                .child(
                    ThreadItem::new("ti-5l", "Thread with every metadata field populated")
                        .icon(IconName::ZedAgent)
                        .project_name("remote-dev")
                        .worktrees(vec![ThreadItemWorktreeInfo {
                            worktree_name: Some("my-worktree".into()),
                            full_path: "/worktrees/my-worktree/zed".into(),
                            highlight_positions: Vec::new(),
                            kind: WorktreeKind::Linked,
                            branch_name: Some("main".into()),
                        }])
                        .added(15)
                        .removed(4)
                        .timestamp("8h"),
                )
                .into_any_element(),
        ),
    ]
}
