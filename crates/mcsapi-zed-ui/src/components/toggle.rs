mod switch;
mod switch_field;

use gpui::ElementId;

use crate::ToggleState;

pub use switch::{Switch, SwitchColor, SwitchLabelPosition};
pub use switch_field::SwitchField;

/// Creates a new switch.
pub fn switch(id: impl Into<ElementId>, toggle_state: ToggleState) -> Switch {
    Switch::new(id, toggle_state)
}
