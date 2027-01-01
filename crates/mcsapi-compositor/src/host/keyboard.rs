//! The one way keys enter the seat, whoever pressed them.

use smithay::{
    backend::input::KeyState,
    input::keyboard::{KeyboardTarget as _, Keycode, Layout},
    utils::SERIAL_COUNTER,
};

use super::Host;
use mcsapi_shell::Shell;

impl<S: Shell> Host<S> {
    /// Routes one key. `seat` is its time when it came from the seat, which
    /// is what an input method may take; keys the shell types carry none.
    pub(super) fn key_event(
        &mut self,
        keycode: Keycode,
        state: KeyState,
        time: u32,
        seat: Option<u32>,
    ) {
        let Some(keyboard) = self.seat.get_keyboard() else {
            return;
        };
        let pressed = state == KeyState::Pressed;
        let raw: u32 = keycode.into();
        let held = keyboard.modifier_state();
        let taken = keyboard.input::<(), _>(
            self,
            keycode,
            state,
            SERIAL_COUNTER.next_serial(),
            time,
            |host, modifiers, handle| host.filter_key(modifiers, &handle, pressed, raw, seat),
        );
        // Smithay says nothing to the client about a key taken from it, and
        // a window that missed the Super key going up drops all typing.
        let now = keyboard.modifier_state();
        if taken.is_some()
            && now != held
            && let Some(focus) = keyboard.current_focus()
        {
            let seat = self.seat.clone();
            focus.modifiers(&seat, self, now, SERIAL_COUNTER.next_serial());
        }
        let layout = now.serialized.layout_effective;
        if layout != held.serialized.layout_effective {
            self.redraw.dirty = true;
            self.shell.layout_switched(self.keymap.name(Layout(layout)));
        }
        // Typing into a window is waiting on it, as a click is.
        if pressed {
            self.ping(self.keyboard_focus);
        }
    }
}
