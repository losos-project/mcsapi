//! What text fields in clients tell the shell, and the input method that
//! types into them.

use std::sync::Mutex;

use mcsapi_protocols::{
    input_method::{InputMethod, InputMethodHandler},
    text_input::{Edit, TextInputHandler, TextInputs},
};
use mcsapi_shell::Shell;
use smithay::{
    desktop::{WindowSurfaceType, layer_map_for_output},
    input::keyboard::{KeymapFile, SerializedMods},
    reexports::{
        wayland_protocols::wp::text_input::zv3::server::{
            zwp_text_input_manager_v3::ZwpTextInputManagerV3, zwp_text_input_v3::ZwpTextInputV3,
        },
        wayland_protocols_misc::zwp_input_method_v2::server::{
            zwp_input_method_keyboard_grab_v2::ZwpInputMethodKeyboardGrabV2,
            zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
            zwp_input_method_v2::ZwpInputMethodV2,
            zwp_input_popup_surface_v2::ZwpInputPopupSurfaceV2,
        },
        wayland_server::{
            delegate_dispatch, delegate_global_dispatch, protocol::wl_surface::WlSurface,
        },
    },
    utils::{Logical, Point},
};

use super::Host;

impl<S: Shell + 'static> TextInputHandler for Host<S> {
    fn text_inputs(&mut self) -> &mut TextInputs {
        &mut self.text_inputs
    }

    /// Tells the shell when the focused text field starts or stops wanting
    /// text input.
    fn text_input_changed(&mut self) {
        if let Some(field) = self.text_inputs.changed() {
            self.shell.text_input(field);
        }
        InputMethod::update(self);
    }
}

impl<S: Shell + 'static> InputMethodHandler for Host<S> {
    fn input_method(&mut self) -> &mut InputMethod {
        &mut self.input_method
    }

    fn surface_origin(&self, surface: &WlSurface) -> Option<Point<i32, Logical>> {
        if let Some(window) = self
            .space
            .elements()
            .find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface))
        {
            return self.space.element_location(window);
        }
        let map = layer_map_for_output(&self.output);
        let layer = map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL)?;
        map.layer_geometry(layer).map(|g| g.loc)
    }

    fn modifiers(&self) -> Option<SerializedMods> {
        self.seat
            .get_keyboard()
            .map(|k| k.modifier_state().serialized)
    }

    fn keymap(&mut self) -> Option<KeymapFile> {
        let keyboard = self.seat.get_keyboard()?;
        keyboard.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().ok()?;
            // SAFETY: the keymap is only borrowed while the lock is held.
            Some(KeymapFile::new(unsafe { xkb.keymap() }))
        })
    }
}

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ZwpTextInputManagerV3: ()] => TextInputs);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwpTextInputManagerV3: ()] => TextInputs);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwpTextInputV3: ()] => TextInputs);
delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ZwpInputMethodManagerV2: ()] => InputMethod);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwpInputMethodManagerV2: ()] => InputMethod);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwpInputMethodV2: Mutex<Edit>] => InputMethod);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwpInputMethodKeyboardGrabV2: ()] => InputMethod);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwpInputPopupSurfaceV2: ()] => InputMethod);
