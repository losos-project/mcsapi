//! The Skydive session: its overlay, the agent's cursor, and the input it
//! takes before the rest of the compositor sees it.

mod paint;
mod pill;
mod session;
mod takeover;

use std::time::Instant;

pub(super) use pill::Pill;
pub(super) use session::Session;
pub(super) use takeover::Takeover;

use super::Host;
use mcsapi_canvas::Pos2;
use mcsapi_nearest::Nearest;
use mcsapi_shell::{
    Command, KeyInput, Shell,
    skydive::{AgentCursorState, KillSwitchAction, StopReason},
};

#[cfg(feature = "gpui")]
use super::{BTN_LEFT, BTN_MIDDLE, BTN_RIGHT};
#[cfg(feature = "gpui")]
use smithay_gpui::{Button, Input};

impl<S: Shell> Host<S> {
    /// Activates the topmost Skydive overlay and secondary agent cursor.
    pub(super) fn start_skydive(&mut self) {
        if self.skydive.active {
            return;
        }
        self.skydive.active = true;
        self.skydive.takeover = Takeover::starting(self.human_pos());
        self.skydive.cursor.activate(self.human_pos(), None);
        self.redraw.dirty = true;
        self.shell.skydive_started();
    }

    /// Immediately halts an active Skydive session, drops pending synthetic
    /// input, clears overlay hit regions, and notifies the shell.
    pub(super) fn stop_skydive(&mut self, reason: StopReason) {
        self.skydive.active = false;
        self.skydive_types(false);
        self.skydive.pill.left();
        self.skydive.takeover = Takeover::default();
        self.skydive.hit_regions.clear();
        self.skydive.cursor.deactivate();
        self.skydive.kill_switch.reset();
        self.drop_agent_input();
        self.set_synthetic(false);
        self.redraw.dirty = true;
        self.shell.skydive_stopped(reason);
    }

    /// Carries out [`Command::SetAgentCursor`].
    pub(super) fn set_agent_cursor(&mut self, command: Command) {
        if let Command::SetAgentCursor {
            active,
            x,
            y,
            clicking,
            label,
        } = command
        {
            self.skydive.cursor = AgentCursorState {
                pos: Pos2::new(x.nearest(), y.nearest()),
                clicking,
                label,
                active,
            };
        }
    }

    /// Where the person's own pointer is, whatever the agent does.
    fn human_pos(&self) -> Pos2 {
        let pointer = self.routing.human_pointer;
        Pos2::new(pointer.x.nearest(), pointer.y.nearest())
    }

    /// Where the person's cursor is drawn: `pointer`, except while Skydive
    /// moves that and draws a cursor of its own.
    pub(super) fn shown_cursor_pos(&self, pointer: Pos2) -> Pos2 {
        if self.skydive.active {
            self.human_pos()
        } else {
            pointer
        }
    }

    /// Whether the overlay hears of the person's pointer. While the session
    /// is locked nobody sees it, and the pointer is the locker's.
    fn skydive_has_pointer(&self) -> bool {
        self.skydive.active && !self.routing.synthetic && !self.lock.locked
    }

    /// The session was locked: the overlay lets go of the pointer and the
    /// keyboard, also in the middle of a drag, whose end it will not hear of.
    pub(super) fn skydive_hidden(&mut self) {
        self.skydive_types(false);
        #[cfg(feature = "gpui")]
        if self.skydive.pill.hovered {
            self.send_to_skydive(Input::Left);
        }
        #[cfg(feature = "gpui")]
        if self.skydive.pill.pressed {
            self.send_to_skydive(Input::Button {
                button: Button::Left,
                pressed: false,
            });
        }
        self.skydive.pill.left();
    }

    /// Hands motion over the overlay's controls to it; `true` if it took it.
    pub(super) fn skydive_takes_motion(&mut self, pos: Pos2) -> bool {
        if !self.skydive_has_pointer() {
            return false;
        }
        let on_it = self.skydive.hit_regions.contains(pos);
        // A drag that began on it stays its own.
        let inside = on_it || self.skydive.pill.pressed;
        if !inside {
            self.person_moved(pos);
        }
        #[cfg(feature = "gpui")]
        if inside {
            self.send_to_skydive(Input::Motion { x: pos.x, y: pos.y });
        } else if self.skydive.pill.hovered {
            self.send_to_skydive(Input::Left);
        }
        self.skydive.pill.hovered = inside;
        inside
    }

    /// Hands a click on the overlay's controls to it; `true` if it took it.
    pub(super) fn skydive_takes_button(&mut self, button: u32, pressed: bool) -> bool {
        if !self.skydive_has_pointer() {
            return false;
        }
        let on_it = self.skydive.hit_regions.contains(self.canvas_pos());
        if pressed {
            self.skydive_types(on_it);
        }
        if !on_it && !self.skydive.pill.pressed {
            self.person_acts();
            return false;
        }
        self.skydive.pill.pressed = pressed;
        #[cfg(feature = "gpui")]
        if let Some(button) = match button {
            BTN_LEFT => Some(Button::Left),
            BTN_RIGHT => Some(Button::Right),
            BTN_MIDDLE => Some(Button::Middle),
            _ => None,
        } {
            self.send_to_skydive(Input::Button { button, pressed });
        }
        #[cfg(not(feature = "gpui"))]
        let _ = (button, pressed);
        true
    }

    /// The human-only kill-switch and toggle hotkey, then what is typed into
    /// the overlay; `true` if `key` was any of them. Runs before overlays,
    /// shortcut inhibitors and clients, so a runaway agent can neither block
    /// nor spoof it.
    pub(super) fn skydive_takes_key(&mut self, key: &KeyInput, keycode: u32) -> bool {
        let action = self.skydive.kill_switch.on_key(
            key.sym,
            key.mods,
            key.pressed,
            self.routing.synthetic,
            self.skydive.active,
            Instant::now(),
        );
        match action {
            KillSwitchAction::None => {
                let typed = self.skydive_typed(key, keycode);
                if !typed && key.pressed && !key.sym.is_modifier_key() {
                    self.person_acts();
                }
                return typed;
            }
            KillSwitchAction::Stop(reason) => self.stop_skydive(reason),
            // Whoever opens it from the keyboard has something to ask.
            KillSwitchAction::Start => {
                self.start_skydive();
                self.skydive_types(true);
            }
        }
        if key.pressed {
            self.routing.consumed_keys.insert(keycode);
        }
        true
    }
}
