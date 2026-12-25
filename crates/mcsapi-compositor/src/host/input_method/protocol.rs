//! `zwp_input_method_v2` as the input method speaks it: connecting, and its
//! edits to the field.

use std::sync::Mutex;

use smithay::{
    reexports::{
        wayland_protocols_misc::zwp_input_method_v2::server::{
            zwp_input_method_manager_v2::{self, ZwpInputMethodManagerV2},
            zwp_input_method_v2::{self, ZwpInputMethodV2},
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource,
            backend::ClientId,
        },
    },
    wayland::compositor::give_role,
};

use super::{
    super::{Host, security::unsandboxed},
    Connected, Popup,
};
use crate::{Shell, text_input::Edit};

/// The role a popup surface takes.
const POPUP_ROLE: &str = "zwp_input_popup_surface_v2";

/// The seat's key repeat, as `add_keyboard` sets it: 30 a second after
/// 400 ms.
const REPEAT: (i32, i32) = (30, 400);

impl<S: Shell + 'static> GlobalDispatch<ZwpInputMethodManagerV2, ()> for Host<S> {
    fn bind(
        _host: &mut Self,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ZwpInputMethodManagerV2>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        unsandboxed(&client)
    }
}

impl<S: Shell + 'static> Dispatch<ZwpInputMethodManagerV2, ()> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        _manager: &ZwpInputMethodManagerV2,
        request: zwp_input_method_manager_v2::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        // There is one seat, so the seat argument needs no lookup.
        if let zwp_input_method_manager_v2::Request::GetInputMethod { input_method, .. } = request {
            let object = data_init.init(input_method, Mutex::new(Edit::default()));
            if host.input_method.im.is_some() {
                object.unavailable();
                return;
            }
            host.input_method.im = Some(Connected {
                object,
                active: None,
                grab: None,
                mods: None,
                popups: Vec::new(),
            });
            host.update_input_method();
        }
    }
}

impl<S: Shell + 'static> Dispatch<ZwpInputMethodV2, Mutex<Edit>> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        object: &ZwpInputMethodV2,
        request: zwp_input_method_v2::Request,
        pending: &Mutex<Edit>,
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        let current = host
            .input_method
            .im
            .as_mut()
            .filter(|im| &im.object == object);
        let mut edit = pending.lock().unwrap_or_else(|e| e.into_inner());
        match request {
            zwp_input_method_v2::Request::CommitString { text } => edit.commit = Some(text),
            zwp_input_method_v2::Request::SetPreeditString {
                text,
                cursor_begin,
                cursor_end,
            } => edit.preedit = Some((text, cursor_begin, cursor_end)),
            zwp_input_method_v2::Request::DeleteSurroundingText {
                before_length,
                after_length,
            } => edit.delete = Some((before_length, after_length)),
            // The serial says which of the field's states the edit was
            // made against; a stale one still applies, as wlroots does.
            zwp_input_method_v2::Request::Commit { .. } => {
                let edit = std::mem::take(&mut *edit);
                if current.is_some_and(|im| im.active.is_some()) {
                    host.text_inputs.apply(edit);
                }
            }
            zwp_input_method_v2::Request::GetInputPopupSurface { id, surface } => {
                if give_role(&surface, POPUP_ROLE).is_err() {
                    object.post_error(0u32, "the surface already has a role");
                    return;
                }
                let popup = data_init.init(id, ());
                if let Some(im) = current {
                    im.popups.push(Popup {
                        object: popup,
                        surface,
                        at: None,
                        sent: None,
                    });
                    drop(edit);
                    host.place_input_popups();
                }
            }
            zwp_input_method_v2::Request::GrabKeyboard { keyboard } => {
                let grab = data_init.init(keyboard, ());
                if let Some(im) = current {
                    grab.repeat_info(REPEAT.0, REPEAT.1);
                    im.grab = Some(grab);
                    drop(edit);
                    host.send_input_method_keymap();
                }
            }
            _ => {}
        }
    }

    fn destroyed(
        host: &mut Self,
        _client: ClientId,
        object: &ZwpInputMethodV2,
        _data: &Mutex<Edit>,
    ) {
        if host
            .input_method
            .im
            .as_ref()
            .is_some_and(|im| &im.object == object)
        {
            // Text it was still composing must not stay on the field.
            if host
                .input_method
                .im
                .take()
                .is_some_and(|im| im.active.is_some())
            {
                host.text_inputs.apply(Edit::default());
            }
        }
    }
}
