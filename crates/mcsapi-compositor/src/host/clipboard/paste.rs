//! Pasting into the chrome.

use mcsapi_canvas::Event;
use smithay::wayland::selection::data_device::{
    current_data_device_selection_userdata, request_data_device_client_selection,
};
use tracing::warn;

use super::{
    super::Host,
    Done, MAX_KEPT_BYTES, SELECTION_READ_TIMEOUT, TEXT,
    transfer::{SelectionTransferGuard, pipe, read_all},
};
use crate::{KeyInput, Keysym, Shell};

impl<S: Shell + 'static> Host<S> {
    /// A paste into the chrome: the host's selection at once,
    /// a client's once it has written it.
    pub(in crate::host) fn paste_into_chrome(&mut self) {
        let own = current_data_device_selection_userdata(&self.seat)
            .map(|clip| clip.as_text())
            .or_else(|| self.clipboard.kept.as_ref().map(|clip| clip.as_text()));
        if let Some(own) = own {
            if let Some(text) = own {
                self.paste_text(text);
            }
            return;
        }
        let Some(mime) = TEXT
            .iter()
            .find(|mime| self.clipboard.offered.iter().any(|m| m == *mime))
        else {
            return;
        };
        let Some(guard) = SelectionTransferGuard::acquire() else {
            return;
        };
        let Some((read, write)) = pipe() else {
            return;
        };
        if request_data_device_client_selection(&self.seat, (*mime).to_owned(), write).is_err() {
            return;
        }
        let done = self.clipboard.done.clone();
        let mime = (*mime).to_owned();
        let spawned = std::thread::Builder::new()
            .name("mcsapi-selection-paste".into())
            .spawn(move || {
                let _guard = guard;
                if let Some((_, bytes)) =
                    read_all(vec![(mime, read)], SELECTION_READ_TIMEOUT, MAX_KEPT_BYTES).pop()
                {
                    let text = String::from_utf8_lossy(&bytes).into_owned();
                    let _ = done.send(Done::Paste(text));
                }
            });
        if let Err(error) = spawned {
            warn!(%error, "cannot start clipboard transfer");
        }
    }

    pub(super) fn paste_text(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        self.chrome_events.push(Event::Pasted(text));
        self.dirty = true;
    }
}

impl KeyInput {
    /// Whether it is the press that pastes: Ctrl+V, Shift+Insert or a key
    /// of its own.
    pub(in crate::host) fn pastes(&self) -> bool {
        let mods = self.mods;
        let (ctrl, shift) = (mods.ctrl && !mods.alt, mods.shift && !mods.alt);
        self.pressed
            && match self.sym {
                Keysym::v | Keysym::V => ctrl && !shift,
                Keysym::Insert => shift && !ctrl,
                Keysym::XF86_Paste => true,
                _ => false,
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctrl_v_and_shift_insert_paste() {
        let key = |sym, ctrl, shift| KeyInput {
            sym,
            text: None,
            pressed: true,
            mods: crate::Modifiers {
                ctrl,
                shift,
                ..Default::default()
            },
        };
        assert!(key(Keysym::v, true, false).pastes());
        assert!(key(Keysym::Insert, false, true).pastes());
        assert!(!key(Keysym::v, false, false).pastes());
        // A terminal's own, which it keeps.
        assert!(!key(Keysym::V, true, true).pastes());
        let released = KeyInput {
            pressed: false,
            ..key(Keysym::v, true, false)
        };
        assert!(!released.pastes());
    }
}
