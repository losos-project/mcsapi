//! The globals of the protocols that Smithay carries out itself.

use smithay::{
    input::SeatState,
    reexports::wayland_server::{DisplayHandle, protocol::wl_shm},
    wayland::{
        compositor::CompositorState,
        output::OutputManagerState,
        pointer_gestures::PointerGesturesState,
        selection::{data_device::DataDeviceState, primary_selection::PrimarySelectionState},
        shell::xdg::{XdgShellState, decoration::XdgDecorationState},
        shm::ShmState,
    },
};

use super::Host;
use mcsapi_shell::Shell;

/// What Smithay keeps for each. Dropping one of them withdraws its global.
pub(super) struct Globals<S: Shell + 'static> {
    pub(super) compositor: CompositorState,
    pub(super) xdg_shell: XdgShellState,
    pub(super) shm: ShmState,
    pub(super) seat: SeatState<Host<S>>,
    pub(super) data_device: DataDeviceState,
    /// `zwp_primary_selection_device_manager_v1`: middle-click paste.
    pub(super) primary_selection: PrimarySelectionState,
    _xdg_decoration: XdgDecorationState,
    _output_manager: OutputManagerState,
    _pointer_gestures: PointerGesturesState,
}

impl<S: Shell + 'static> Globals<S> {
    /// Offers them all; `seat` came before, with the seat itself.
    pub(super) fn new(dh: &DisplayHandle, seat: SeatState<Host<S>>) -> Self {
        Self {
            primary_selection: PrimarySelectionState::new::<Host<S>>(dh),
            compositor: CompositorState::new::<Host<S>>(dh),
            xdg_shell: XdgShellState::new::<Host<S>>(dh),
            _xdg_decoration: XdgDecorationState::new::<Host<S>>(dh),
            // Beside the two every compositor has, the byte orders screen
            // captures can be written in (`FORMATS` in
            // `mcsapi_protocols::capture`): a client sharing the screen
            // allocates its buffers in whichever it negotiated.
            shm: ShmState::new::<Host<S>>(
                dh,
                vec![wl_shm::Format::Xbgr8888, wl_shm::Format::Abgr8888],
            ),
            _output_manager: OutputManagerState::new_with_xdg_output::<Host<S>>(dh),
            _pointer_gestures: PointerGesturesState::new::<Host<S>>(dh),
            seat,
            data_device: DataDeviceState::new::<Host<S>>(dh),
        }
    }
}
