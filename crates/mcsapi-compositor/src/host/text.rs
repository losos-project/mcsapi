//! What text fields in clients tell the shell.

use super::Host;
use crate::{Shell, text_input::TextInputs};

impl<S: Shell + 'static> Host<S> {
    pub(crate) fn text_inputs_mut(&mut self) -> &mut TextInputs {
        &mut self.text_inputs
    }

    /// Tells the shell when the focused text field starts or stops wanting
    /// text input.
    pub(crate) fn text_input_changed(&mut self) {
        if let Some(field) = self.text_inputs.changed() {
            self.shell.text_input(field);
        }
        self.update_input_method();
    }
}
