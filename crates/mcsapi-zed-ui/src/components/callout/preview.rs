//! The component gallery preview of [`Callout`].

use super::Callout;
use crate::prelude::*;
use component::ComponentExample;
use gpui::AnyElement;

impl Component for Callout {
    fn scope() -> ComponentScope {
        ComponentScope::DataDisplay
    }

    fn description() -> &'static str {
        "Used to display a callout for situations where the user \
        needs to know some information, and likely make a decision. \
        This might be a thread running out of tokens, \
        or running out of prompts on a plan and needing to upgrade."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        v_flex()
            .gap_4()
            .child(example_group(Self::basic_examples()).vertical())
            .child(example_group_with_title("Severity", Self::severity_examples()).vertical())
            .into_any_element()
    }
}

impl Callout {
    fn single_action() -> Button {
        Button::new("got-it", "Got it").label_size(LabelSize::Small)
    }

    fn multiple_actions() -> Div {
        h_flex()
            .gap_0p5()
            .child(Button::new("update", "Backup & Update").label_size(LabelSize::Small))
            .child(Button::new("dismiss", "Dismiss").label_size(LabelSize::Small))
    }

    fn basic_examples() -> Vec<ComponentExample> {
        vec![
            single_example(
                "Simple with Title Only",
                Callout::new()
                    .icon(IconName::Info)
                    .title("System maintenance scheduled for tonight")
                    .actions_slot(Self::single_action())
                    .into_any_element(),
            )
            .width(px(580.)),
            single_example(
                "With Title and Description",
                Callout::new()
                    .icon(IconName::Warning)
                    .title("Your settings contain deprecated values")
                    .description(
                        "We'll backup your current settings and update them to the new format.",
                    )
                    .actions_slot(Self::single_action())
                    .into_any_element(),
            )
            .width(px(580.)),
            single_example(
                "Error with Multiple Actions",
                Callout::new()
                    .icon(IconName::Close)
                    .title("Thread reached the token limit")
                    .description("Start a new thread from a summary to continue the conversation.")
                    .actions_slot(Self::multiple_actions())
                    .into_any_element(),
            )
            .width(px(580.)),
            single_example(
                "Multi-line Description",
                Callout::new()
                    .icon(IconName::Sparkle)
                    .title("Upgrade to Pro")
                    .description("• Unlimited threads\n• Priority support\n• Advanced analytics")
                    .actions_slot(Self::multiple_actions())
                    .into_any_element(),
            )
            .width(px(580.)),
            single_example(
                "Scrollable Long Description",
                Callout::new()
                    .severity(Severity::Error)
                    .icon(IconName::XCircle)
                    .title("Very Long API Error Description")
                    .description_slot(Self::long_error())
                    .actions_slot(Self::single_action())
                    .into_any_element(),
            )
            .width(px(580.)),
        ]
    }

    /// An error of more lines than a callout shows without scrolling.
    fn long_error() -> Div {
        v_flex().gap_1().children(
            [
                "You exceeded your current quota.",
                "For more information, visit the docs.",
                "Error details:",
                "• Quota exceeded for metric",
                "• Limit: 0",
                "• Model: gemini-3.1-pro",
                "Please retry in 26.33s.",
                "Additional details:",
                "- Request ID: abc123def456",
                "- Timestamp: 2024-01-15T10:30:00Z",
                "- Region: us-central1",
                "- Service: generativelanguage.googleapis.com",
                "- Error Code: RESOURCE_EXHAUSTED",
                "- Retry After: 26s",
                "This error occurs when you have exceeded your API quota.",
            ]
            .into_iter()
            .map(|t| Label::new(t).size(LabelSize::Small).color(Color::Muted)),
        )
    }

    fn severity_examples() -> Vec<ComponentExample> {
        vec![
            single_example(
                "Info",
                Callout::new()
                    .icon(IconName::Info)
                    .title("System maintenance scheduled for tonight")
                    .actions_slot(Self::single_action())
                    .into_any_element(),
            ),
            single_example(
                "Warning",
                Callout::new()
                    .severity(Severity::Warning)
                    .icon(IconName::Triangle)
                    .title("System maintenance scheduled for tonight")
                    .actions_slot(Self::single_action())
                    .into_any_element(),
            ),
            single_example(
                "Error",
                Callout::new()
                    .severity(Severity::Error)
                    .icon(IconName::XCircle)
                    .title("System maintenance scheduled for tonight")
                    .actions_slot(Self::single_action())
                    .into_any_element(),
            ),
            single_example(
                "Success",
                Callout::new()
                    .severity(Severity::Success)
                    .icon(IconName::Check)
                    .title("System maintenance scheduled for tonight")
                    .actions_slot(Self::single_action())
                    .into_any_element(),
            ),
        ]
    }
}
