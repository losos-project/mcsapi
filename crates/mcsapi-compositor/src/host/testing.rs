//! A compositor with no screen and no shell, and an app speaking the wire
//! protocol to it, for tests of what a client can make Smithay do.

use std::{os::unix::net::UnixStream, sync::Arc};

use smithay::{
    backend::renderer::utils::on_commit_buffer_handler,
    delegate_compositor, delegate_keyboard_shortcuts_inhibit, delegate_seat,
    delegate_single_pixel_buffer, delegate_viewporter, delegate_xdg_shell,
    desktop::{PopupKind, PopupManager, Window},
    input::{Seat, SeatHandler, SeatState, pointer::CursorImageStatus},
    reexports::wayland_server::{
        Client, Display,
        backend::ClientData,
        protocol::{wl_buffer::WlBuffer, wl_seat::WlSeat, wl_surface::WlSurface},
    },
    utils::Serial,
    wayland::{
        buffer::BufferHandler,
        compositor::{CompositorClientState, CompositorHandler, CompositorState},
        keyboard_shortcuts_inhibit::{
            KeyboardShortcutsInhibitHandler, KeyboardShortcutsInhibitState,
            KeyboardShortcutsInhibitor,
        },
        shell::xdg::{
            PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
        },
        single_pixel_buffer::SinglePixelBufferState,
        viewporter::ViewporterState,
    },
};

mod app;

pub(super) use app::{App, Shown};

/// The compositor's side.
pub(super) struct Compositor {
    surfaces: CompositorState,
    xdg_shell: XdgShellState,
    seats: SeatState<Self>,
    shortcuts: KeyboardShortcutsInhibitState,
    popups: PopupManager,
    pub(super) seat: Seat<Self>,
    /// The app's windows, in the order it made them.
    pub(super) windows: Vec<Window>,
}

/// The compositor and its display, which an [`App`] talks to.
pub(super) struct Session {
    display: Display<Compositor>,
    pub(super) compositor: Compositor,
}

impl Session {
    /// A session with one app connected.
    pub(super) fn with_app() -> (Self, App) {
        let display = Display::<Compositor>::new().unwrap();
        let dh = display.handle();
        SinglePixelBufferState::new::<Compositor>(&dh);
        ViewporterState::new::<Compositor>(&dh);
        let mut seats = SeatState::new();
        let seat = seats.new_wl_seat(&dh, "seat0");
        let compositor = Compositor {
            surfaces: CompositorState::new::<Compositor>(&dh),
            xdg_shell: XdgShellState::new::<Compositor>(&dh),
            seats,
            shortcuts: KeyboardShortcutsInhibitState::new::<Compositor>(&dh),
            popups: PopupManager::default(),
            seat,
            windows: Vec::new(),
        };
        let (ours, theirs) = UnixStream::pair().unwrap();
        let client = Arc::new(TestClient::default());
        display.handle().insert_client(ours, client).unwrap();
        let mut session = Self {
            display,
            compositor,
        };
        let app = App::connect(theirs, &mut session);
        (session, app)
    }

    /// Handles what the app sent, and sends it what that caused.
    fn turn(&mut self) {
        self.display.dispatch_clients(&mut self.compositor).unwrap();
        self.display.flush_clients().unwrap();
    }
}

#[derive(Default)]
struct TestClient(CompositorClientState);

impl ClientData for TestClient {}

impl BufferHandler for Compositor {
    fn buffer_destroyed(&mut self, _buffer: &WlBuffer) {}
}

impl CompositorHandler for Compositor {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.surfaces
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client.get_data::<TestClient>().unwrap().0
    }

    fn commit(&mut self, surface: &WlSurface) {
        on_commit_buffer_handler::<Self>(surface);
        self.popups.commit(surface);
        for window in &self.windows {
            window.on_commit();
            let toplevel = window.toplevel().unwrap();
            if !toplevel.is_initial_configure_sent() {
                toplevel.send_configure();
            }
        }
        if let Some(PopupKind::Xdg(popup)) = self.popups.find_popup(surface)
            && !popup.is_initial_configure_sent()
        {
            popup.send_configure().unwrap();
        }
    }
}

impl XdgShellHandler for Compositor {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        self.windows.push(Window::new_wayland_window(surface));
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        self.popups.track_popup(PopupKind::Xdg(surface)).unwrap();
    }

    fn grab(&mut self, _surface: PopupSurface, _seat: WlSeat, _serial: Serial) {}

    fn reposition_request(&mut self, _: PopupSurface, _: PositionerState, _token: u32) {}
}

impl SeatHandler for Compositor {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seats
    }

    fn focus_changed(&mut self, _seat: &Seat<Self>, _focused: Option<&WlSurface>) {}

    fn cursor_image(&mut self, _seat: &Seat<Self>, _image: CursorImageStatus) {}
}

impl KeyboardShortcutsInhibitHandler for Compositor {
    fn keyboard_shortcuts_inhibit_state(&mut self) -> &mut KeyboardShortcutsInhibitState {
        &mut self.shortcuts
    }

    fn new_inhibitor(&mut self, inhibitor: KeyboardShortcutsInhibitor) {
        inhibitor.activate();
    }
}

delegate_compositor!(Compositor);
delegate_xdg_shell!(Compositor);
delegate_seat!(Compositor);
delegate_single_pixel_buffer!(Compositor);
delegate_viewporter!(Compositor);
delegate_keyboard_shortcuts_inhibit!(Compositor);
