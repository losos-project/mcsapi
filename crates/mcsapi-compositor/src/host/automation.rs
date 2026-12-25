//! Globals for tools that drive the session from outside its windows, all
//! hidden from sandboxed clients (see `security`):
//!
//! - `ext_data_control_manager_v1` and `zwlr_data_control_manager_v1`: the
//!   clipboard and primary selection without a focused window (wl-copy and
//!   wl-paste, clipboard managers).
//! - `zwp_virtual_keyboard_manager_v1`: keys with the tool's own keymap
//!   (wtype, on-screen keyboards). Smithay sends them straight to the
//!   focused client, so they do not reach the shell's shortcuts.
//! - `zwlr_virtual_pointer_manager_v1`: pointer motion, buttons and scrolling
//!   (wayvnc, ydotool-like tools). These take the same path as a real mouse,
//!   so they reach the chrome and clients alike, and the
//!   shell is told the input is synthetic (`Shell::input_source`), as with
//!   `Command::Input`.

use smithay::{
    delegate_data_control, delegate_ext_data_control, delegate_virtual_keyboard_manager,
    reexports::{
        wayland_protocols_wlr::virtual_pointer::v1::server::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1,
        wayland_server::DisplayHandle,
    },
    wayland::{
        selection::{
            ext_data_control::{
                DataControlHandler as ExtDataControlHandler,
                DataControlState as ExtDataControlState,
            },
            primary_selection::PrimarySelectionState,
            wlr_data_control::{DataControlHandler, DataControlState},
        },
        virtual_keyboard::VirtualKeyboardManagerState,
    },
};

use super::{Host, security::unsandboxed};
use mcsapi_shell::Shell;

mod virtual_pointer;

pub(super) struct Automation {
    wlr_data_control: DataControlState,
    ext_data_control: ExtDataControlState,
    _virtual_keyboard: VirtualKeyboardManagerState,
}

impl Automation {
    pub(super) fn new<S: Shell + 'static>(
        dh: &DisplayHandle,
        primary: &PrimarySelectionState,
    ) -> Self {
        dh.create_global::<Host<S>, ZwlrVirtualPointerManagerV1, ()>(2, ());
        Self {
            wlr_data_control: DataControlState::new::<Host<S>, _>(dh, Some(primary), unsandboxed),
            ext_data_control: ExtDataControlState::new::<Host<S>, _>(
                dh,
                Some(primary),
                unsandboxed,
            ),
            _virtual_keyboard: VirtualKeyboardManagerState::new::<Host<S>, _>(dh, unsandboxed),
        }
    }
}

impl<S: Shell + 'static> DataControlHandler for Host<S> {
    fn data_control_state(&self) -> &DataControlState {
        &self.automation.wlr_data_control
    }
}

impl<S: Shell + 'static> ExtDataControlHandler for Host<S> {
    fn data_control_state(&self) -> &ExtDataControlState {
        &self.automation.ext_data_control
    }
}

delegate_data_control!(@<S: Shell + 'static> Host<S>);
delegate_ext_data_control!(@<S: Shell + 'static> Host<S>);
delegate_virtual_keyboard_manager!(@<S: Shell + 'static> Host<S>);
