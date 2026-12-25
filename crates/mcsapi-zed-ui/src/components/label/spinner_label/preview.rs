//! The component preview of [`SpinnerLabel`].

use super::SpinnerLabel;
use crate::prelude::*;

impl Component for SpinnerLabel {
    fn scope() -> ComponentScope {
        ComponentScope::Loading
    }

    fn name() -> &'static str {
        "Spinner Label"
    }

    fn sort_name() -> &'static str {
        "Spinner Label"
    }

    fn description() -> &'static str {
        "A text-based loading indicator that animates through a sequence of \
        unicode glyphs to show ongoing or indeterminate work."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        let examples = vec![
            single_example("Default", SpinnerLabel::new().into_any_element()),
            single_example(
                "Dots Variant",
                SpinnerLabel::dots_variant().into_any_element(),
            ),
            single_example("Sand Variant", SpinnerLabel::sand().into_any_element()),
        ];

        example_group(examples).vertical().into_any_element()
    }
}
