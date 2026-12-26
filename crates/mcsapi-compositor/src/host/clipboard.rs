//! The clipboard: one for the whole session, as on any desktop. A window
//! copies with its own Ctrl+C and another pastes with its own Ctrl+V,
//! whichever app, sandbox or virtual machine each window comes from. A
//! machine's windows are clients like any other (through waypipe, scrcpy,
//! FreeRDP or the macOS window client), so no copy step stands between
//! them, unlike Qubes' Ctrl+Shift+C and Ctrl+Shift+V.
//!
//! What a client cannot do is read the clipboard without the keyboard:
//! `wl_data_device` offers the selection only to the focused client, and
//! the data-control globals that read it from anywhere are hidden from
//! sandboxed clients (see `automation` and `security`).
//!
//! Three things make it behave as people expect:
//!
//! - **What was copied outlives the window it came from.** A Wayland
//!   selection is served by the client that set it, so closing the window,
//!   or shutting down the machine it ran in, used to empty the clipboard.
//!   The host copies the common types of each new selection ([`KEPT`]) as
//!   soon as it is set, and offers that copy itself once its owner is gone.
//!   Only an explicit clear (a client setting no selection) empties it.
//! - **The chrome takes part.** What its GPUI app copies is served here. Ctrl+V and
//!   Shift+Insert become a `Pasted` event for it; a paste reads whoever holds
//!   the selection, a machine's window included, without blocking the
//!   session.
//! - **Nothing a client does can stall the session.** Every read and write
//!   runs on a thread of its own with a deadline, at most
//!   [`MAX_SELECTION_TRANSFERS`] at a time, and what is kept is capped
//!   ([`MAX_KEPT_BYTES`]).

#[cfg(feature = "gpui")]
mod copies;
mod keep;
mod paste;
#[cfg(test)]
mod tests;
mod transfer;
mod write;

use std::{os::fd::OwnedFd, sync::Arc, time::Duration};

use smithay::{
    input::Seat,
    reexports::{
        calloop::{
            LoopHandle,
            channel::{self, Channel, Sender},
        },
        wayland_server::Client,
    },
    wayland::selection::{
        SelectionHandler, SelectionSource, SelectionTarget, data_device::DataDeviceHandler,
    },
};
use tracing::warn;

use self::{transfer::SelectionTransferGuard, write::write_selection};
use super::Host;
use mcsapi_shell::Shell;

const SELECTION_WRITE_TIMEOUT: Duration = Duration::from_secs(5);
/// How long a client gets to hand over the selection: a machine's window
/// answers over vsock, which is quick, but a guest under load is not.
const SELECTION_READ_TIMEOUT: Duration = Duration::from_secs(5);
/// The most a kept copy holds, all its types together. A selection bigger
/// than this (a large picture) is still pasted from its owner while it
/// lives, just not kept after it.
const MAX_KEPT_BYTES: usize = 64 << 20;

/// The text types, best first, that a paste into the chrome reads.
const TEXT: &[&str] = &[
    "text/plain;charset=utf-8",
    "UTF8_STRING",
    "text/plain",
    "TEXT",
    "STRING",
];

/// A selection the host serves itself: what the chrome copied, or the kept copy of a client's.
#[derive(Debug, Default)]
pub struct Clip {
    types: Vec<(String, Arc<[u8]>)>,
}

impl Clip {
    fn mime_types(&self) -> Vec<String> {
        self.types.iter().map(|(mime, _)| mime.clone()).collect()
    }

    fn get(&self, mime: &str) -> Option<&Arc<[u8]>> {
        self.types.iter().find(|(m, _)| m == mime).map(|(_, b)| b)
    }

    /// The best text it has, for a paste into the chrome.
    fn as_text(&self) -> Option<String> {
        TEXT.iter()
            .find_map(|mime| self.get(mime))
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
    }

    fn is_empty(&self) -> bool {
        self.types.is_empty()
    }
}

/// What a transfer thread hands back to the session.
enum Done {
    /// The copy of the selection set in `generation`.
    Kept { generation: u64, clip: Clip },
    /// Text for a paste into the chrome.
    Paste(String),
}

pub(super) struct Clipboard<S: Shell + 'static> {
    handle: LoopHandle<'static, Host<S>>,
    done: Sender<Done>,
    /// Goes up with every change of the selection, so a copy or a paste
    /// that finishes after the selection moved on is dropped.
    generation: u64,
    /// The types the client holding the selection offers; empty while the
    /// host holds it, or nobody does.
    offered: Vec<String>,
    /// The client that set the selection: the one with the keyboard, which
    /// `wl_data_device` requires. (A data-control client, such as wl-copy,
    /// sets it without the keyboard; then this is whoever had it, and the
    /// kept copy stands in for the same text a little early.)
    owner: Option<Client>,
    /// The copy of the client's selection, once read.
    kept: Option<Arc<Clip>>,
}

impl<S: Shell + 'static> Clipboard<S> {
    pub(super) fn new(handle: LoopHandle<'static, Host<S>>) -> Self {
        let (done, results): (Sender<Done>, Channel<Done>) = channel::channel();
        let inserted = handle.insert_source(results, |event, (), host| {
            if let channel::Event::Msg(done) = event {
                host.clipboard_done(done);
            }
        });
        if let Err(e) = inserted {
            warn!(error = %e, "cannot watch clipboard transfers");
        }
        Self {
            handle,
            done,
            generation: 0,
            offered: Vec::new(),
            owner: None,
            kept: None,
        }
    }
}

impl<S: Shell + 'static> SelectionHandler for Host<S> {
    type SelectionUserData = Arc<Clip>;

    fn new_selection(
        &mut self,
        ty: SelectionTarget,
        source: Option<SelectionSource>,
        seat: Seat<Self>,
    ) {
        if ty == SelectionTarget::Clipboard {
            self.clipboard_changed(source, &seat);
        }
    }

    fn send_selection(
        &mut self,
        _ty: SelectionTarget,
        mime_type: String,
        fd: OwnedFd,
        _seat: Seat<Self>,
        user_data: &Self::SelectionUserData,
    ) {
        let Some(bytes) = user_data.get(&mime_type).cloned() else {
            return;
        };
        let Some(guard) = SelectionTransferGuard::acquire() else {
            return;
        };
        if let Err(error) = std::thread::Builder::new()
            .name("mcsapi-selection-send".into())
            .spawn(move || {
                let _guard = guard;
                let _ = write_selection(fd, &bytes, SELECTION_WRITE_TIMEOUT);
            })
        {
            warn!(%error, "cannot start clipboard transfer");
        }
    }
}

impl<S: Shell + 'static> DataDeviceHandler for Host<S> {
    fn data_device_state(&self) -> &smithay::wayland::selection::data_device::DataDeviceState {
        &self.globals.data_device
    }
}
