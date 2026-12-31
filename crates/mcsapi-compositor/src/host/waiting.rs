//! Windows of programs the shell started ahead of time. They draw as if they
//! were on screen, so that they are finished when somebody wants them, and
//! nobody but the shell learns that they are there.

use std::time::Duration;

use smithay::{
    backend::renderer::utils::import_surface_tree,
    desktop::Window,
    reexports::wayland_server::{Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    utils::IsAlive,
};
use tracing::debug;

use super::Host;
use mcsapi_shell::Shell;

/// A window that waits, and the process whose it is.
pub(super) struct Waiting {
    process: u32,
    window: Window,
}

impl<S: Shell + 'static> Host<S> {
    /// The process at the other end of `surface`'s connection, from the
    /// socket's peer credentials, which the client can't make up.
    pub(super) fn process_of(&self, surface: &WlSurface) -> Option<u32> {
        self.process_at(surface.client()?.id())
    }

    /// The same for the connection itself.
    pub(super) fn process_at(&self, client: ClientId) -> Option<u32> {
        let backend = self.display.backend_handle();
        let credentials = backend.get_client_credentials(client).ok()?;
        u32::try_from(credentials.pid).ok()
    }

    /// Lets a new window wait if the shell says so, and otherwise gives it
    /// back to be shown.
    pub(super) fn wait(&mut self, surface: &WlSurface, window: Window) -> Option<Window> {
        let waits = self
            .process_of(surface)
            .and_then(|process| Some((process, self.shell.window_waits(process)?)));
        let Some((process, size)) = waits else {
            return Some(window);
        };
        if let Some(toplevel) = window.toplevel() {
            toplevel.with_pending_state(|state| state.size = Some(size.into()));
            toplevel.send_configure();
        }
        self.waiting.push(Waiting { process, window });
        None
    }

    /// After a commit to the window `root` is of: the shell hears that a
    /// waiting window drew.
    pub(super) fn waiting_committed(&mut self, root: &WlSurface) {
        let Some(waiting) = self.waiting.iter().find(|w| w.is_of(root)) else {
            return;
        };
        waiting.window.on_commit();
        let (process, size) = (waiting.process, waiting.window.geometry().size);
        #[cfg(feature = "kms")]
        let copied = !self.copies_wait();
        #[cfg(not(feature = "kms"))]
        let copied = true;
        // Now, rather than in the frame that shows it: a large one takes
        // several milliseconds to copy.
        if copied && let Err(e) = import_surface_tree(self.backend.renderer(), root) {
            debug!("a waiting window's picture is copied when it is shown: {e}");
        }
        if size.w > 0 && size.h > 0 {
            self.shell.waiting_drew(process);
        }
    }

    /// Shows every window of `process` that waits, in the order it made
    /// them, as if each were new.
    pub(super) fn show_waiting(&mut self, process: u32) {
        let (shown, waiting) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition(|w| w.process == process);
        self.waiting = waiting;
        let shown: Vec<Waiting> = shown;
        for Waiting { window, .. } in shown.into_iter().filter(|w| w.window.alive()) {
            let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else {
                continue;
            };
            self.manage(&surface, window);
            self.size_committed(&surface);
        }
        // Up to a frame sooner than the next tick.
        self.loop_handle.insert_idle(|host| {
            host.render();
        });
    }

    /// A waiting window is gone, whoever ended it.
    pub(super) fn forget_waiting(&mut self, surface: &WlSurface) {
        self.waiting.retain(|w| !w.is_of(surface));
    }

    /// Tells the waiting windows that a frame was shown, or they would stop
    /// at their first: a toolkit draws the next one only then.
    pub(super) fn waiting_send_frames(&self, now: Duration) {
        for Waiting { window, .. } in &self.waiting {
            window.send_frame(&self.output, now, Some(Duration::ZERO), |_, _| {
                Some(self.output.clone())
            });
        }
    }
}

impl Waiting {
    fn is_of(&self, surface: &WlSurface) -> bool {
        self.window
            .toplevel()
            .is_some_and(|t| t.wl_surface() == surface)
    }

    /// The window, for what goes over every window there is.
    pub(super) const fn window(&self) -> &Window {
        &self.window
    }
}
