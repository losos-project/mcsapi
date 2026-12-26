//! The input method's keyboard grab: the seat's keys and keymap.

use super::{InputMethod, InputMethodHandler};
use mcsapi_nearest::Nearest as _;
use smithay::{
    reexports::{
        wayland_protocols_misc::zwp_input_method_v2::server::zwp_input_method_keyboard_grab_v2::{
            self, ZwpInputMethodKeyboardGrabV2,
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle,
            backend::ClientId,
            protocol::wl_keyboard::{KeyState, KeymapFormat},
        },
    },
    utils::SERIAL_COUNTER,
};
use tracing::warn;

impl InputMethod {
    /// Hands a key from the seat to the input method's keyboard grab while
    /// it is active. Returns whether the grab took it.
    pub fn key<D: InputMethodHandler>(
        host: &mut D,
        keycode: u32,
        pressed: bool,
        time: u32,
    ) -> bool {
        let grab = host
            .input_method()
            .im
            .as_ref()
            .and_then(|im| im.grab.clone().filter(|_| im.active.is_some()));
        let take = if pressed {
            grab.is_some() && host.input_method().grabbed.insert(keycode)
        } else {
            host.input_method().grabbed.remove(&keycode)
        };
        if !take {
            return false;
        }
        let Some(grab) = grab.or_else(|| host.input_method().im.as_ref()?.grab.clone()) else {
            // The grab went away mid-press: the release is swallowed, as
            // the press was.
            return true;
        };
        let state = if pressed {
            KeyState::Pressed
        } else {
            KeyState::Released
        };
        // The grab speaks wl_keyboard: evdev codes, 8 below xkb's.
        grab.key(
            SERIAL_COUNTER.next_serial().into(),
            time,
            keycode.saturating_sub(8),
            state,
        );
        let mods = host.modifiers();
        if let Some(im) = &mut host.input_method().im
            && let Some(mods) = mods
            && im.mods != Some(mods)
        {
            im.mods = Some(mods);
            grab.modifiers(
                SERIAL_COUNTER.next_serial().into(),
                mods.depressed,
                mods.latched,
                mods.locked,
                mods.layout_effective,
            );
        }
        true
    }

    /// Sends the seat's keymap to the input method's keyboard grab.
    pub fn send_keymap<D: InputMethodHandler>(host: &mut D) {
        let Some(grab) = host
            .input_method()
            .im
            .as_ref()
            .and_then(|im| im.grab.clone())
        else {
            return;
        };
        let Some(file) = host.keymap() else {
            return;
        };
        if let Err(e) = file.with_fd(true, |fd, size| {
            grab.keymap(KeymapFormat::XkbV1, fd, size.nearest());
        }) {
            warn!(error = %e, "cannot send the keymap to the input method");
        }
        if let Some(im) = &mut host.input_method().im {
            im.mods = None;
        }
    }
}

impl<D: InputMethodHandler> Dispatch<ZwpInputMethodKeyboardGrabV2, (), D> for InputMethod {
    fn request(
        _host: &mut D,
        _client: &Client,
        _grab: &ZwpInputMethodKeyboardGrabV2,
        _request: zwp_input_method_keyboard_grab_v2::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        // Release is its only request, handled in `destroyed`.
    }

    fn destroyed(host: &mut D, _client: ClientId, grab: &ZwpInputMethodKeyboardGrabV2, _data: &()) {
        if let Some(im) = &mut host.input_method().im
            && im.grab.as_ref() == Some(grab)
        {
            im.grab = None;
        }
    }
}
