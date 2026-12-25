//! Keeping a copy of a client's selection, and serving it once its owner has
//! gone.

use std::sync::Arc;

use smithay::{
    input::Seat,
    reexports::wayland_server::{DisplayHandle, Resource},
    wayland::selection::{
        SelectionSource,
        data_device::{
            SelectionRequestError, request_data_device_client_selection, set_data_device_selection,
        },
    },
};
use tracing::{debug, warn};

use super::{
    super::Host,
    Clip, Clipboard, Done, MAX_KEPT_BYTES, SELECTION_READ_TIMEOUT,
    transfer::{SelectionTransferGuard, pipe, read_all},
};
use mcsapi_shell::Shell;

/// The types kept of a selection, in the order they are read. Text in the
/// names Wayland and X11 apps ask for, HTML for formatted text, and the
/// lists of files that file managers copy. An app's own formats, which it
/// may render on demand at some cost, are left to the app while it runs.
const KEPT: &[&str] = &[
    "text/plain;charset=utf-8",
    "text/plain",
    "UTF8_STRING",
    "STRING",
    "TEXT",
    "text/html",
    "text/uri-list",
    "x-special/gnome-copied-files",
];

impl<S: Shell + 'static> Clipboard<S> {
    /// Offers `clip` to clients as the host's own selection.
    pub(super) fn serve(&mut self, dh: &DisplayHandle, seat: &Seat<Host<S>>, clip: Arc<Clip>) {
        self.generation += 1;
        self.offered.clear();
        self.owner = None;
        self.kept = None;
        set_data_device_selection(dh, seat, clip.mime_types(), clip);
    }
}

impl<S: Shell + 'static> Host<S> {
    /// A client set the clipboard, or cleared it. Smithay calls this before
    /// it takes the new selection in, so the copy is read once this dispatch
    /// is over.
    pub(super) fn clipboard_changed(&mut self, source: Option<SelectionSource>, seat: &Seat<Self>) {
        let clipboard = &mut self.clipboard;
        clipboard.generation += 1;
        clipboard.kept = None;
        let Some(source) = source else {
            clipboard.offered.clear();
            clipboard.owner = None;
            return;
        };
        clipboard.offered = source.mime_types();
        clipboard.owner = seat
            .get_keyboard()
            .and_then(|k| k.current_focus())
            .and_then(|surface| surface.client());
        let generation = clipboard.generation;
        clipboard
            .handle
            .insert_idle(move |host| host.keep(generation));
    }

    /// Reads the kept types of the client's selection on a thread of its
    /// own, unless the selection has moved on already.
    fn keep(&mut self, generation: u64) {
        let clipboard = &self.clipboard;
        if clipboard.generation != generation {
            return;
        }
        let mut wanted: Vec<&str> = KEPT
            .iter()
            .copied()
            .filter(|mime| clipboard.offered.iter().any(|m| m == mime))
            .collect();
        // One picture, PNG when there is one: apps offer a picture in every
        // format they can convert it to, and convert each one asked for.
        let picture = clipboard
            .offered
            .iter()
            .find(|m| *m == "image/png")
            .or_else(|| clipboard.offered.iter().find(|m| m.starts_with("image/")));
        wanted.extend(picture.map(String::as_str));
        if wanted.is_empty() {
            return;
        }
        let Some(guard) = SelectionTransferGuard::acquire() else {
            debug!("clipboard busy; not keeping this selection");
            return;
        };
        let mut reads = Vec::new();
        for mime in wanted {
            let Some((read, write)) = pipe() else {
                return;
            };
            match request_data_device_client_selection(&self.seat, mime.to_owned(), write) {
                Ok(()) => reads.push((mime.to_owned(), read)),
                // Gone or replaced since: nothing to keep.
                Err(_) => return,
            }
        }
        let done = self.clipboard.done.clone();
        let spawned = std::thread::Builder::new()
            .name("mcsapi-selection-keep".into())
            .spawn(move || {
                let _guard = guard;
                let types = read_all(reads, SELECTION_READ_TIMEOUT, MAX_KEPT_BYTES);
                let clip = Clip {
                    types: types
                        .into_iter()
                        .map(|(mime, bytes)| (mime, bytes.into()))
                        .collect(),
                };
                let _ = done.send(Done::Kept { generation, clip });
            });
        if let Err(error) = spawned {
            warn!(%error, "cannot start clipboard transfer");
        }
    }

    pub(super) fn clipboard_done(&mut self, done: Done) {
        match done {
            Done::Kept { generation, clip } => {
                if generation == self.clipboard.generation && !clip.is_empty() {
                    self.clipboard.kept = Some(Arc::new(clip));
                    // The owner may have gone while its selection was read.
                    self.clipboard_owner_check();
                }
            }
            Done::Paste(text) => self.paste_text(text),
        }
    }

    /// Takes over the selection with its kept copy once the client that set
    /// it has gone: its last window closed, or its machine shut down. Called
    /// after every dispatch, so cheap when nothing changed.
    pub(in crate::host) fn clipboard_owner_check(&mut self) {
        let clipboard = &self.clipboard;
        let Some(owner) = &clipboard.owner else {
            return;
        };
        if clipboard.kept.is_none() || owner.get_credentials(&self.display).is_ok() {
            return;
        }
        self.restore_kept();
    }

    /// After the keyboard moved: Smithay drops a selection whose source has
    /// gone when it next offers it, which covers sources that went without
    /// their client (a data-control client's, whose owner is unknown).
    pub(in crate::host) fn clipboard_focus_changed(&mut self) {
        if self.clipboard.kept.is_none() || !self.clipboard_empty() {
            return;
        }
        self.restore_kept();
    }

    fn restore_kept(&mut self) {
        if let Some(kept) = self.clipboard.kept.take() {
            debug!("the clipboard's owner went; serving its kept copy");
            self.clipboard.serve(&self.display, &self.seat, kept);
        }
    }

    /// Whether nobody holds the selection. Smithay has no question for
    /// that, but asking a selection for a type no selection has tells:
    /// only an empty one answers that there is none.
    fn clipboard_empty(&self) -> bool {
        let Some((_, write)) = pipe() else {
            return false;
        };
        matches!(
            request_data_device_client_selection(&self.seat, String::new(), write),
            Err(SelectionRequestError::NoSelection)
        )
    }
}
