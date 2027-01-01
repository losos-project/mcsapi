//! The keymap of the seat's keyboard, as the host reads it.
//!
//! Smithay only lends its own keymap to unsafe code, so the host compiles the
//! same configuration once more, whenever it gives the keyboard a new one.

use smithay::{
    backend::input::Keycode,
    input::keyboard::{KeymapFile, Keysym, Layout, XkbConfig, xkb},
};

pub(super) struct Keymap(xkb::Keymap);

impl Keymap {
    /// None if xkbcommon does not know a name in `config`.
    pub(super) fn compile(config: &XkbConfig<'_>) -> Option<Self> {
        xkb::Keymap::new_from_names(
            &xkb::Context::new(xkb::CONTEXT_NO_FLAGS),
            config.rules,
            config.model,
            config.layout,
            config.variant,
            config.options.clone(),
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        )
        .map(Self)
    }

    /// The first key producing `sym` in `layout`, and whether it needs Shift.
    pub(super) fn key_for(&self, sym: Keysym, layout: Layout) -> Option<(Keycode, bool)> {
        let mut found = None;
        self.0.key_for_each(|keymap, code| {
            if found.is_none() {
                found = (0..2)
                    .find(|&level| {
                        keymap
                            .key_get_syms_by_level(code, layout.0, level)
                            .contains(&sym)
                    })
                    .map(|level| (code, level == 1));
            }
        });
        found
    }

    /// What xkeyboard-config calls `layout`, such as `Slovak (QWERTY)`.
    pub(super) fn name(&self, layout: Layout) -> &str {
        self.0.layout_get_name(layout.0)
    }

    /// Whether a key that gives `sym` switches the layout, as Caps Lock does
    /// with the option `grp:caps_toggle`.
    pub(super) fn switches(sym: Keysym) -> bool {
        (Keysym::ISO_Next_Group.raw()..=Keysym::ISO_Last_Group_Lock.raw()).contains(&sym.raw())
    }

    /// The keymap in a file, to send to a client.
    pub(super) fn file(&self) -> KeymapFile {
        KeymapFile::new(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use smithay::{backend::input::KeyState, input::keyboard::FilterResult, utils::SERIAL_COUNTER};

    use super::*;
    use crate::host::testing::Session;

    fn config(layout: &str) -> XkbConfig<'_> {
        XkbConfig {
            layout,
            ..XkbConfig::default()
        }
    }

    #[test]
    fn a_symbol_is_found_with_the_shift_it_needs() {
        let keymap = Keymap::compile(&config("us,sk")).unwrap();
        let q = Keycode::new(24);
        assert_eq!(keymap.key_for(Keysym::q, Layout(0)), Some((q, false)));
        assert_eq!(keymap.key_for(Keysym::Q, Layout(0)), Some((q, true)));
        assert_eq!(keymap.key_for(Keysym::ccaron, Layout(0)), None);
        assert!(keymap.key_for(Keysym::ccaron, Layout(1)).is_some());
        assert!(Keymap::compile(&config("no such layout")).is_none());
    }

    #[test]
    fn caps_lock_switches_the_layout_and_with_shift_is_caps_lock() {
        let (mut session, _app) = Session::with_app();
        let compositor = &mut session.compositor;
        let config = XkbConfig {
            options: Some("grp:caps_toggle".to_owned()),
            variant: ",qwerty",
            ..config("us,sk")
        };
        let keymap = Keymap::compile(&config).unwrap();
        let keyboard = compositor.seat.add_keyboard(config, 400, 30).unwrap();
        let (caps, shift) = (Keycode::new(66), Keycode::new(50));
        let mut press = |key, state| {
            let serial = SERIAL_COUNTER.next_serial();
            let switched = keyboard.input(compositor, key, state, serial, 0, |_, _, handle| {
                FilterResult::Intercept(Keymap::switches(handle.modified_sym()))
            });
            let held = keyboard.modifier_state();
            let layout = Layout(held.serialized.layout_effective);
            (switched, keymap.name(layout), held.caps_lock)
        };
        let (down, up) = (KeyState::Pressed, KeyState::Released);
        assert_eq!(press(caps, down), (Some(true), "Slovak (QWERTY)", false));
        press(caps, up);
        press(shift, down);
        assert_eq!(press(caps, down), (Some(false), "Slovak (QWERTY)", true));
        press(caps, up);
        press(shift, up);
        assert_eq!(press(caps, down), (Some(true), "English (US)", true));
    }

    #[test]
    fn its_keys_are_those_of_the_seats_keyboard() {
        let (mut session, _app) = Session::with_app();
        let compositor = &mut session.compositor;
        let keyboard = compositor
            .seat
            .add_keyboard(XkbConfig::default(), 400, 30)
            .unwrap();
        keyboard.set_xkb_config(compositor, config("sk")).unwrap();
        let keymap = Keymap::compile(&config("sk")).unwrap();
        keyboard.with_xkb_state(compositor, |context| {
            let seat = context.xkb().lock().unwrap();
            let layout = seat.active_layout();
            keymap.0.key_for_each(|copy, code| {
                assert_eq!(
                    copy.key_get_syms_by_level(code, layout.0, 0),
                    seat.raw_syms_for_key_in_layout(code, layout)
                );
            });
        });
    }
}
