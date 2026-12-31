//! Running a session: opening the backend and the event loop, and what they
//! are given before the first frame.

use std::ffi::OsString;

use smithay::{
    desktop::{Space, Window},
    input::{Seat, SeatState, keyboard::XkbConfig},
    output::Output,
    reexports::{calloop::EventLoop, wayland_server::Display},
};

use super::{
    Host, Result,
    backend::{Backend, Opened},
    frame_timer,
    keymap::Keymap,
    output::open_output,
    sources,
};
use crate::Compositor;
use mcsapi_a11y as a11y;
use mcsapi_shell::{Keysym, Modifiers, Shell};

#[cfg(feature = "gpui")]
use super::gpui::Layer;

#[cfg(feature = "kms")]
use super::bare_seat;

/// What a session has before its host is made.
pub(super) struct Setup<S: Shell + 'static> {
    pub(super) shell: S,
    pub(super) vrr: bool,
    #[cfg(feature = "gpui")]
    pub(super) gpui: Option<Layer>,
    #[cfg(feature = "gpui")]
    pub(super) enhanced_assistance_overlay: Option<Layer>,
    pub(super) bus_menus: bool,
    pub(super) enhanced_assistance_hotkey: Option<(Keysym, Modifiers)>,
    pub(super) merger: a11y::Merger,
    pub(super) socket_name: OsString,
    pub(super) seat_state: SeatState<Host<S>>,
    pub(super) seat: Seat<Host<S>>,
    pub(super) keymap: Keymap,
    pub(super) space: Space<Window>,
    pub(super) output: Output,
    pub(super) backend: Backend,
    pub(super) refresh_mhz: u32,
}

/// Runs a session until the shell or its window ends it.
pub(crate) fn run<S: Shell + 'static>(config: Compositor<S>) -> Result {
    let Compositor {
        shell,
        size,
        title,
        vrr,
        bus_menus,
        launch,
        runtime,
        jobs,
        #[cfg(feature = "kms")]
        renderer,
        #[cfg(feature = "gpui")]
        gpui,
        #[cfg(feature = "gpui")]
        enhanced_assistance_overlay,
        enhanced_assistance_hotkey,
        ..
    } = config;
    let merger = a11y::Merger::new(title.clone());
    let mut event_loop: EventLoop<Host<S>> = EventLoop::try_new()?;
    let handle = event_loop.handle();
    let display: Display<Host<S>> = Display::new()?;
    let dh = display.handle();

    let opened = Opened::open(
        title,
        size,
        #[cfg(feature = "kms")]
        renderer,
    )?;
    let backend = opened.backend;
    let refresh_mhz = backend.first_refresh_mhz();
    let output = open_output::<S>(&dh, &backend, refresh_mhz);

    let mut seat_state = SeatState::new();
    let mut seat = seat_state.new_wl_seat(&dh, "seat0");
    seat.add_keyboard(XkbConfig::default(), 400, 30)?;
    let keymap = Keymap::compile(&XkbConfig::default()).ok_or("cannot compile the keymap")?;
    seat.add_pointer();

    let mut space = Space::default();
    space.map_output(&output, (0, 0));

    let socket_name = sources::accept_clients(&handle)?;
    sources::read_requests(&handle, display)?;

    #[cfg(feature = "gpui")]
    if gpui.is_some() || enhanced_assistance_overlay.is_some() {
        backend.load_gpui_driver();
    }
    let setup = Setup {
        shell,
        vrr,
        bus_menus,
        // The size asked for is what GPUI's windows start at.
        #[cfg(feature = "gpui")]
        gpui: gpui
            .map(|app| Layer::start(app, size, &handle))
            .transpose()?,
        #[cfg(feature = "gpui")]
        enhanced_assistance_overlay: enhanced_assistance_overlay
            .map(|app| Layer::start(app, size, &handle))
            .transpose()?,
        enhanced_assistance_hotkey,
        merger,
        socket_name,
        seat_state,
        seat,
        keymap,
        space,
        output,
        backend,
        refresh_mhz,
    };
    let mut host = Host::new(setup, &dh, &handle, event_loop.get_signal());
    #[cfg(feature = "atspi")]
    {
        host.access.atspi = Some(sources::watch_screen_readers(&handle)?);
    }
    let size = host.backend.size();
    host.shell.set_output((size.w, size.h));
    host.shell
        .session_started(&host.socket_name.to_string_lossy());

    if let Some(events) = opened.window {
        handle.insert_source(events, |event, (), host| host.winit_event(event))?;
    }
    #[cfg(feature = "kms")]
    if let Some(seat) = opened.seat {
        bare_seat::watch(&handle, seat)?;
    }
    if let Some(jobs) = jobs {
        sources::run_jobs(&handle, jobs)?;
    }
    sources::start_clients(&handle, runtime, launch)?;
    sources::watch_children(&handle)?;
    frame_timer::start(&handle)?;

    let run_result = event_loop.run(None, &mut host, |host| {
        host.space.refresh();
        host.popups.cleanup();
        host.clipboard_owner_check();
        let _ = host.display.flush_clients();
    });
    host.end_children();
    run_result?;
    Ok(())
}
