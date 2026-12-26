//! What Smithay asks of the seat and the output: focus, the cursor and the
//! selections that follow the keyboard.

use smithay::{
    delegate_data_device, delegate_output, delegate_pointer_gestures, delegate_primary_selection,
    delegate_seat,
    input::{Seat, SeatHandler, SeatState, pointer::CursorImageStatus},
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    wayland::{
        output::OutputHandler,
        selection::{
            data_device::{ClientDndGrabHandler, ServerDndGrabHandler, set_data_device_focus},
            primary_selection::{
                PrimarySelectionHandler, PrimarySelectionState, set_primary_focus,
            },
        },
    },
};

use super::Host;
use mcsapi_protocols::text_input::TextInputHandler as _;
use mcsapi_shell::Shell;

impl<S: Shell + 'static> SeatHandler for Host<S> {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.globals.seat
    }

    fn cursor_image(&mut self, seat: &Seat<Self>, image: CursorImageStatus) {
        self.set_cursor(seat, image);
    }

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        let client = focused.and_then(|s| self.display.get_client(s.id()).ok());
        set_data_device_focus(&self.display, seat, client.clone());
        set_primary_focus(&self.display, seat, client);
        self.clipboard_focus_changed();
        self.text_inputs.set_focus(focused.cloned());
        self.text_input_changed();
    }
}

impl<S: Shell + 'static> PrimarySelectionHandler for Host<S> {
    fn primary_selection_state(&self) -> &PrimarySelectionState {
        &self.globals.primary_selection
    }
}

impl<S: Shell + 'static> ClientDndGrabHandler for Host<S> {}
impl<S: Shell + 'static> ServerDndGrabHandler for Host<S> {}
impl<S: Shell> OutputHandler for Host<S> {}

delegate_seat!(@<S: Shell + 'static> Host<S>);
delegate_data_device!(@<S: Shell + 'static> Host<S>);
delegate_primary_selection!(@<S: Shell + 'static> Host<S>);
delegate_pointer_gestures!(@<S: Shell + 'static> Host<S>);
delegate_output!(@<S: Shell + 'static> Host<S>);
