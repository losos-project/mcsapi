//! What the input method hears of the focused field.

use smithay::reexports::wayland_protocols_misc::zwp_input_method_v2::server::zwp_input_method_v2::ZwpInputMethodV2;

use super::super::Host;
use crate::{Shell, text_input::Field};

/// Tells the input method about `field`.
fn send_field(im: &ZwpInputMethodV2, field: &Field) {
    if let Some((text, cursor, anchor)) = &field.surrounding {
        im.surrounding_text(text.clone(), *cursor, *anchor);
    }
    im.text_change_cause(field.cause);
    im.content_type(field.hint, field.purpose);
}

impl<S: Shell + 'static> Host<S> {
    /// Activates the input method for the enabled field, deactivates it when
    /// there is none, and passes on what the field committed.
    pub(in crate::host) fn update_input_method(&mut self) {
        let dirty = self.text_inputs.take_dirty();
        let field = self
            .text_inputs
            .field()
            .map(|(object, _, field)| (object.clone(), field.clone()));
        let Some(im) = &mut self.input_method.im else {
            return;
        };
        let now = field.as_ref().map(|(object, _)| object.clone());
        if im.active != now {
            // Activating again resets its state, so a switch from one field
            // to another needs no deactivate.
            match &field {
                Some((_, field)) => {
                    im.object.activate();
                    send_field(&im.object, field);
                }
                None => im.object.deactivate(),
            }
            im.object.done();
            im.active = now;
        } else if dirty && let Some((_, field)) = &field {
            send_field(&im.object, field);
            im.object.done();
        }
        self.place_input_popups();
    }
}
