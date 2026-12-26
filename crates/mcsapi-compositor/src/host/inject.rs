//! Input the shell injects ([`mcsapi_shell::Command::Input`]), fed through the same
//! paths as the seat's.

use smithay::{
    backend::input::{AxisSource, ButtonState, KeyState, Keycode},
    input::keyboard::Keysym,
};
use tracing::warn;

use super::{BTN_LEFT, BTN_MIDDLE, BTN_RIGHT, Host};
use mcsapi_canvas::Pos2;
use mcsapi_nearest::Nearest as _;
use mcsapi_shell::{Input, KeyInput, Modifier, Modifiers, MouseButton, Shell};

impl<S: Shell> Host<S> {
    /// Feeds injected input through the same paths as the seat's.
    pub(super) fn inject(&mut self, input: Input) {
        self.set_synthetic(true);
        let time = self.now_ms();
        let code = |button| match button {
            MouseButton::Left => BTN_LEFT,
            MouseButton::Right => BTN_RIGHT,
            MouseButton::Middle => BTN_MIDDLE,
        };
        match input {
            Input::Move { x, y } => {
                if self.skydive.active {
                    self.skydive
                        .cursor
                        .move_to(Pos2::new(x.nearest(), y.nearest()));
                }
                self.move_pointer(x, y, time);
            }
            Input::Button { button, pressed } => {
                if self.skydive.active {
                    self.skydive.cursor.set_clicking(pressed);
                }
                let state = if pressed {
                    ButtonState::Pressed
                } else {
                    ButtonState::Released
                };
                self.pointer_button(code(button), state, time);
            }
            Input::Click { x, y, button } => {
                if self.skydive.active {
                    self.skydive
                        .cursor
                        .move_to(Pos2::new(x.nearest(), y.nearest()));
                    self.skydive.cursor.set_clicking(true);
                }
                self.move_pointer(x, y, time);
                self.pointer_button(code(button), ButtonState::Pressed, time);
                self.pointer_button(code(button), ButtonState::Released, time);
                if self.skydive.active {
                    self.skydive.cursor.set_clicking(false);
                }
            }
            Input::Scroll { dx, dy } => {
                // A client moves about 60 pixels for one step of a wheel,
                // which is 15 units; the chrome goes by pixels.
                let units = if self.chrome_scrolls() { 1.0 } else { 0.25 };
                let (dx, dy) = (f64::from(dx) * units, f64::from(dy) * units);
                self.axis(dx, dy, AxisSource::Wheel, time);
            }
            Input::Key { sym, mods } => {
                if !self.press_key(sym, mods, time) {
                    warn!(?sym, "no key for this keysym in the keymap");
                }
            }
            // A focused field that asked for text input gets the text as
            // one commit; line breaks and tabs stay keys, since they
            // usually mean "submit" or "next field" rather than text.
            Input::Text(text)
                if !text.contains(['\n', '\t']) && self.text_inputs.commit_string(&text) => {}
            Input::Text(text) => {
                for c in text.chars() {
                    let sym = match c {
                        '\n' => Keysym::Return,
                        '\t' => Keysym::Tab,
                        c => Keysym::from_char(c),
                    };
                    if !self.press_key(sym, Modifiers::default(), time) {
                        self.type_into_shell(c);
                    }
                }
            }
        }
    }

    fn move_pointer(&mut self, x: i32, y: i32, time: u32) {
        let size = self.backend.size();
        self.pointer = (
            f64::from(x.clamp(0, (size.w - 1).max(0))),
            f64::from(y.clamp(0, (size.h - 1).max(0))),
        )
            .into();
        self.pointer_motion(time);
    }

    /// Presses and releases the key that produces `sym`, holding `mods`
    /// (and Shift, if the layout puts `sym` on the shifted level). Returns
    /// `false` if the keymap has no such key.
    pub(super) fn press_key(&mut self, sym: Keysym, mods: Modifiers, time: u32) -> bool {
        let Some((keycode, shifted)) = self.keycode_for(sym) else {
            return false;
        };
        let mut held = Vec::new();
        for (on, modifier) in [
            (mods.holds(Modifier::Control), Keysym::Control_L),
            (mods.holds(Modifier::Alt), Keysym::Alt_L),
            (mods.holds(Modifier::Logo), Keysym::Super_L),
            (mods.holds(Modifier::Shift) || shifted, Keysym::Shift_L),
        ] {
            if on && let Some((code, _)) = self.keycode_for(modifier) {
                held.push(code);
            }
        }
        for &code in &held {
            self.key_event(code, KeyState::Pressed, time, None);
        }
        self.key_event(keycode, KeyState::Pressed, time, None);
        self.key_event(keycode, KeyState::Released, time, None);
        for &code in held.iter().rev() {
            self.key_event(code, KeyState::Released, time, None);
        }
        true
    }

    /// The key producing `sym` in the active layout, and whether it needs
    /// Shift.
    fn keycode_for(&mut self, sym: Keysym) -> Option<(Keycode, bool)> {
        let keyboard = self.seat.get_keyboard()?;
        keyboard.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().ok()?;
            let layout = xkb.active_layout();
            // SAFETY: the keymap is only borrowed while the lock is held.
            let keymap = unsafe { xkb.keymap() };
            let mut found = None;
            keymap.key_for_each(|_, code| {
                if found.is_some() {
                    return;
                }
                for level in 0..2 {
                    if keymap
                        .key_get_syms_by_level(code, layout.0, level)
                        .contains(&sym)
                    {
                        found = Some((code, level == 1));
                        return;
                    }
                }
            });
            found
        })
    }

    /// Offers a character the keymap lacks to the shell, which may have a
    /// field for it. Wayland clients only take keys, so they miss it.
    pub(super) fn type_into_shell(&mut self, c: char) {
        if self.lock.locked {
            return;
        }
        for pressed in [true, false] {
            let _ = self.shell.key(&KeyInput {
                sym: Keysym::from_char(c),
                text: Some(c),
                pressed,
                mods: Modifiers::default(),
            });
        }
    }
}
