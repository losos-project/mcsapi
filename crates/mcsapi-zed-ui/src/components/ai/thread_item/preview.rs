//! The component gallery preview of [`ThreadItem`].

mod projects;
mod worktrees;

use super::{AgentThreadStatus, ThreadItem, ThreadItemWorktreeInfo, WorktreeKind};
use crate::prelude::*;
use component::ComponentExample;
use projects::project_examples;
use worktrees::worktree_examples;

impl Component for ThreadItem {
    fn scope() -> ComponentScope {
        ComponentScope::Agent
    }

    fn description() -> &'static str {
        "A row representing an agent thread in a list, showing its title, status, \
        timestamp, and contextual metadata such as worktree and branch information."
    }

    fn preview(_window: &mut Window, cx: &mut App) -> AnyElement {
        let color = cx.theme().colors();
        let bg = color.surface_background;

        let container = || {
            v_flex()
                .w_72()
                .border_1()
                .border_color(color.border_variant)
                .bg(bg)
        };

        let mut thread_item_examples = status_examples(&container);
        thread_item_examples.extend(worktree_examples(&container));
        thread_item_examples.extend(project_examples(&container));
        thread_item_examples.extend(interaction_examples(&container));

        example_group(thread_item_examples)
            .vertical()
            .into_any_element()
    }
}

fn status_examples(container: &dyn Fn() -> Div) -> Vec<ComponentExample> {
    vec![
        single_example(
            "Default",
            container()
                .child(
                    ThreadItem::new("ti-1", "Linking to the Agent Panel Depending on Settings")
                        .icon(IconName::AiOpenAi)
                        .timestamp("15m"),
                )
                .into_any_element(),
        ),
        single_example(
            "Waiting for Confirmation",
            container()
                .child(
                    ThreadItem::new("ti-2b", "Execute shell command in terminal")
                        .timestamp("2h")
                        .status(AgentThreadStatus::WaitingForConfirmation),
                )
                .into_any_element(),
        ),
        single_example(
            "Error",
            container()
                .child(
                    ThreadItem::new("ti-2c", "Failed to connect to language server")
                        .timestamp("5h")
                        .status(AgentThreadStatus::Error),
                )
                .into_any_element(),
        ),
        single_example(
            "Running Agent",
            container()
                .child(
                    ThreadItem::new("ti-3", "Add line numbers option to FileEditBlock")
                        .icon(IconName::AiClaude)
                        .timestamp("23h")
                        .status(AgentThreadStatus::Running),
                )
                .into_any_element(),
        ),
    ]
}

fn interaction_examples(container: &dyn Fn() -> Div) -> Vec<ComponentExample> {
    vec![
        single_example(
            "Focused Item (Keyboard Selection)",
            container()
                .child(
                    ThreadItem::new("ti-7", "Implement keyboard navigation")
                        .icon(IconName::AiClaude)
                        .timestamp("12h")
                        .focused(true),
                )
                .into_any_element(),
        ),
        single_example(
            "Action Slot",
            container()
                .child(
                    ThreadItem::new("ti-9", "Hover to see action button")
                        .icon(IconName::AiClaude)
                        .timestamp("6h")
                        .hovered(true)
                        .action_slot(
                            IconButton::new("delete", IconName::Trash)
                                .icon_size(IconSize::Small)
                                .icon_color(Color::Muted),
                        ),
                )
                .into_any_element(),
        ),
    ]
}

fn linked_worktree(
    name: &'static str,
    full_path: &'static str,
    branch: Option<&'static str>,
) -> ThreadItemWorktreeInfo {
    ThreadItemWorktreeInfo {
        worktree_name: Some(name.into()),
        full_path: full_path.into(),
        highlight_positions: Vec::new(),
        kind: WorktreeKind::Linked,
        branch_name: branch.map(Into::into),
    }
}
