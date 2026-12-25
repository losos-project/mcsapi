//! The component gallery preview of [`UpdateButton`].

use super::UpdateButton;
use crate::prelude::*;
use gpui::{AnyElement, prelude::*};

impl Component for UpdateButton {
    fn scope() -> ComponentScope {
        ComponentScope::Collaboration
    }

    fn name() -> &'static str {
        "UpdateButton"
    }

    fn description() -> &'static str {
        "A button component displayed in the title bar to \
        show auto-update status and allow users to restart Zed."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        let version = "1.3.0+stable.2025051";

        v_flex()
            .gap_6()
            .children(vec![
                example_group_with_title(
                    "Progress States",
                    vec![
                        single_example("Checking", UpdateButton::checking().into_any_element()),
                        single_example(
                            "Downloading",
                            UpdateButton::downloading(Some(0.45))
                                .tooltip(UpdateButton::downloading_tooltip_message(
                                    version,
                                    Some(0.45),
                                ))
                                .into_any_element(),
                        ),
                        single_example(
                            "Installing",
                            UpdateButton::installing(version).into_any_element(),
                        ),
                        single_example("Up to Date", UpdateButton::up_to_date().into_any_element()),
                    ],
                ),
                example_group_with_title(
                    "Actionable States",
                    vec![
                        single_example(
                            "Ready to Update",
                            UpdateButton::updated(version).into_any_element(),
                        ),
                        single_example(
                            "Error",
                            UpdateButton::errored("Network timeout").into_any_element(),
                        ),
                    ],
                ),
            ])
            .into_any_element()
    }
}
