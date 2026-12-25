//! What wakes the event loop beside input and frames: clients, screen readers,
//! jobs and the session's own programs.

use std::{ffi::OsString, os::fd::AsFd as _, sync::Arc, time::Duration};

use smithay::{
    reexports::{
        calloop::{
            Interest, LoopHandle, Mode as CalloopMode, PostAction, channel,
            generic::Generic,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::Display,
    },
    wayland::socket::ListeningSocketSource,
};
use tracing::warn;

use super::{Host, Result, client::ClientState};
use crate::Job;
use mcsapi_shell::{RuntimeClient, Shell};

/// Opens the public socket, and returns its name.
pub(super) fn accept_clients<S: Shell + 'static>(
    handle: &LoopHandle<'static, Host<S>>,
) -> Result<OsString> {
    let socket = ListeningSocketSource::new_auto()?;
    let socket_name = socket.socket_name().to_os_string();
    handle.insert_source(socket, |stream, (), host| {
        if let Err(e) = host
            .display
            .insert_client(stream, Arc::new(ClientState::default()))
        {
            warn!(error = %e, "rejected client");
        }
    })?;
    Ok(socket_name)
}

/// Carries out what clients ask of `display` as it comes. The loop watches a
/// duplicate of the display's descriptor, so that the callback can own the
/// display itself.
pub(super) fn read_requests<S: Shell + 'static>(
    handle: &LoopHandle<'static, Host<S>>,
    mut display: Display<Host<S>>,
) -> Result {
    let requests = display.as_fd().try_clone_to_owned()?;
    handle.insert_source(
        Generic::new(requests, Interest::READ, CalloopMode::Level),
        move |_, _, host| {
            // Most requests change what is shown, and an idle client sends
            // none, so any of them is reason enough to build a frame. What
            // they change is on their surfaces, which `draw` redraws where
            // they say they changed, or in the placements and passes the
            // frame is built from; what else they change marks the frame
            // `dirty` where it is handled (a session lock, display power).
            host.redraw.requested = true;
            display.dispatch_clients(host)?;
            Ok(PostAction::Continue)
        },
    )?;
    Ok(())
}

/// Offers the desktop's tree on the AT-SPI bus, and answers what is asked
/// there.
#[cfg(feature = "atspi")]
pub(super) fn watch_screen_readers<S: Shell + 'static>(
    handle: &LoopHandle<'static, Host<S>>,
) -> Result<mcsapi_a11y::atspi::Bridge> {
    let (sender, requests) = channel::channel();
    let bridge = mcsapi_a11y::atspi::Bridge::new(sender);
    handle.insert_source(requests, |event, (), host| {
        if let channel::Event::Msg(request) = event {
            host.redraw.dirty = true;
            host.atspi_request(&request);
            host.run_commands();
        }
    })?;
    Ok(bridge)
}

/// Runs the jobs other threads send for the shell.
pub(super) fn run_jobs<S: Shell + 'static>(
    handle: &LoopHandle<'static, Host<S>>,
    jobs: channel::Channel<Job<S>>,
) -> Result {
    handle.insert_source(jobs, |event, (), host| {
        if let channel::Event::Msg(job) = event {
            let job: Job<S> = job;
            host.redraw.dirty = true;
            job(&mut host.shell);
            host.run_commands();
        }
    })?;
    Ok(())
}

/// Starts the session's own programs and apps once it is up.
pub(super) fn start_clients<S: Shell + 'static>(
    handle: &LoopHandle<'static, Host<S>>,
    runtime: Vec<RuntimeClient>,
    launch: Vec<String>,
) -> Result {
    handle.insert_source(
        Timer::from_duration(Duration::from_millis(300)),
        move |_, (), host| {
            for client in &runtime {
                host.spawn_runtime(client.clone());
            }
            for app in &launch {
                host.launch(app);
            }
            TimeoutAction::Drop
        },
    )?;
    Ok(())
}

/// Looks every second for programs that exited and windows that hang.
pub(super) fn watch_children<S: Shell + 'static>(handle: &LoopHandle<'static, Host<S>>) -> Result {
    handle.insert_source(
        Timer::from_duration(Duration::from_secs(1)),
        |_, (), host| {
            host.reap_children();
            host.check_responding();
            TimeoutAction::ToDuration(Duration::from_secs(1))
        },
    )?;
    Ok(())
}
