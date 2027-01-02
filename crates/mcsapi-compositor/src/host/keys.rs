//! Keys: which the chrome, the shell and the client get.

use smithay::input::keyboard::{FilterResult, KeysymHandle, ModifiersState};

use super::{Host, keymap::Keymap};
use mcsapi_protocols::input_method::InputMethod;
use mcsapi_shell::{KeyInput, KeyRoute, Shell};

#[cfg(feature = "kms")]
use super::backend::Backend;
#[cfg(feature = "kms")]
use mcsapi_nearest::Nearest as _;

impl<S: Shell + 'static> Host<S> {
    /// Routes a key: shell shortcut, chrome, or the focused client.
    pub(super) fn filter_key(
        &mut self,
        modifiers: &ModifiersState,
        handle: &KeysymHandle<'_>,
        pressed: bool,
        keycode: u32,
        // When the key came from the seat; keys the shell types are
        // synthetic and never go to an input method.
        time: Option<u32>,
    ) -> FilterResult<()> {
        let consumed_release = !pressed && self.routing.consumed_keys.remove(&keycode);
        let modified = handle.modified_sym();
        // Ctrl+Alt+F1–F12 on the bare seat: nothing else switches VTs once
        // the compositor owns the keyboard.
        #[cfg(feature = "kms")]
        if let Backend::Kms(k) = &mut self.backend {
            let first = mcsapi_shell::Keysym::XF86_Switch_VT_1.raw();
            let raw = modified.raw();
            if (first..first + 12).contains(&raw) {
                if pressed {
                    k.change_vt((raw - first + 1).nearest());
                }
                return FilterResult::Intercept(());
            }
        }
        // The key that switches the layout did so already. No client gets it:
        // a guest's system would take it for its own Caps Lock.
        let released = !pressed && self.routing.layout_keys.remove(&keycode);
        if released || pressed && Keymap::switches(modified) {
            if pressed {
                self.routing.layout_keys.insert(keycode);
            }
            return FilterResult::Intercept(());
        }
        // A locked session's keys all go to the locker.
        if self.lock.locked {
            return FilterResult::Forward;
        }
        let sym = handle
            .raw_latin_sym_or_raw_current_sym()
            .unwrap_or(modified);
        let text = modified
            .key_char()
            .filter(|c| !c.is_control() && !modifiers.ctrl && !modifiers.alt && !modifiers.logo);
        let key = KeyInput {
            sym,
            text,
            pressed,
            mods: modifiers.into(),
        };
        if self.enhanced_assistance_takes_key(&key, keycode) {
            return FilterResult::Intercept(());
        }
        // What would go to a Wayland client goes to an input method's
        // keyboard grab instead while it is active.
        let forward = |host: &mut Self| match time {
            Some(time) if InputMethod::key(host, keycode, pressed, time) => {
                FilterResult::Intercept(())
            }
            _ => FilterResult::Forward,
        };
        // An overlay gets every key, shell shortcuts included; a panel or
        // layer surface holding the keyboard gets what the shell leaves.
        if self.overlay().is_some() {
            return forward(self);
        }
        if self.panels.focus.is_some() || self.wlr_exclusive_keyboard().is_some() {
            return match shell_key_route(&mut self.shell, &key, consumed_release) {
                KeyRoute::Consume => {
                    if pressed {
                        self.routing.consumed_keys.insert(keycode);
                    }
                    FilterResult::Intercept(())
                }
                _ => forward(self),
            };
        }
        // A client holding the shortcuts (a VM viewer, a remote desktop)
        // gets keys the shell would take; releases of presses the shell
        // took before still go to the shell, and so do keys it never gives.
        let taken = self.shortcuts_inhibited() && !self.shell.keeps_key(&key);
        let shell_route = if taken && !consumed_release {
            KeyRoute::Client
        } else {
            shell_key_route(&mut self.shell, &key, consumed_release)
        };
        match shell_route {
            KeyRoute::Consume => {
                if pressed {
                    self.routing.consumed_keys.insert(keycode);
                }
            }
            // The chrome reads its keys in the shell; only what is pasted
            // comes to it from here.
            KeyRoute::Chrome => {
                if key.pastes() {
                    self.paste_into_chrome();
                }
            }
            KeyRoute::Client => return forward(self),
        }
        FilterResult::Intercept(())
    }
}

fn shell_key_route(shell: &mut impl Shell, key: &KeyInput, consumed_release: bool) -> KeyRoute {
    let route = shell.key(key);
    if consumed_release {
        KeyRoute::Consume
    } else {
        route
    }
}

#[cfg(test)]
mod tests {
    use mcsapi::WindowId;

    use super::*;
    use mcsapi_shell::{Modifiers, Placement};

    struct TestShell {
        keys: Vec<bool>,
    }

    impl Shell for TestShell {
        fn map_window(&mut self, _app_id: &str, _title: &str) -> WindowId {
            WindowId::new(1).unwrap()
        }

        fn unmap_window(&mut self, _window: WindowId) {}

        fn set_output(&mut self, _size: (i32, i32)) {}

        fn focused(&self) -> Option<WindowId> {
            None
        }

        fn placements(&self) -> Vec<Placement> {
            Vec::new()
        }

        fn key(&mut self, key: &KeyInput) -> KeyRoute {
            self.keys.push(key.pressed);
            if key.pressed {
                KeyRoute::Consume
            } else {
                KeyRoute::Client
            }
        }
    }

    #[test]
    fn consumed_key_release_reaches_shell_but_not_client() {
        let mut shell = TestShell { keys: Vec::new() };
        let key = |pressed| KeyInput {
            sym: mcsapi_shell::Keysym::Escape,
            text: None,
            pressed,
            mods: Modifiers::default(),
        };

        assert_eq!(
            shell_key_route(&mut shell, &key(true), false),
            KeyRoute::Consume
        );
        assert_eq!(
            shell_key_route(&mut shell, &key(false), true),
            KeyRoute::Consume
        );
        assert_eq!(shell.keys, [true, false]);
    }
}
