//! Gallery examples of a thread with several worktrees or with project details.

use super::super::ThreadItem;
use super::linked_worktree;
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
                            linked_worktree("jade-glen", "/worktrees/jade-glen/zed", None),
                            linked_worktree("fawn-otter", "/worktrees/fawn-otter/zed-slides", None),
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
                            linked_worktree("jade-glen", "/worktrees/jade-glen/zed", Some("fix")),
                            linked_worktree(
                                "fawn-otter",
                                "/worktrees/fawn-otter/zed-slides",
                                Some("main"),
                            ),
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
                        .worktrees(vec![linked_worktree(
                            "jade-glen",
                            "/worktrees/jade-glen/zed",
                            Some("feature-branch"),
                        )])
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
                        .worktrees(vec![linked_worktree(
                            "jade-glen",
                            "/worktrees/jade-glen/zed",
                            Some("feature"),
                        )])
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
                        .worktrees(vec![linked_worktree(
                            "my-worktree",
                            "/worktrees/my-worktree/zed",
                            Some("main"),
                        )])
                        .added(15)
                        .removed(4)
                        .timestamp("8h"),
                )
                .into_any_element(),
        ),
    ]
}
