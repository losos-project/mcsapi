//! The Skydive session: its overlay, the agent's cursor, and the input it
//! takes before the rest of the compositor sees it.

#[cfg(feature = "gpui")]
mod keys;
mod pill;

use std::time::Instant;

pub(super) use pill::Pill;

use super::{Host, Pass};
use crate::skydive::{AgentCursorState, KillSwitchAction, StopReason};
use crate::{Command, KeyInput, Shell};
#[cfg(feature = "gpui")]
use mcsapi_canvas::Color32;
use mcsapi_canvas::{Pos2, Rect};

#[cfg(feature = "gpui")]
use super::{BTN_LEFT, BTN_MIDDLE, BTN_RIGHT, gpui};
#[cfg(feature = "gpui")]
use smithay_gpui::{Button, Input};

impl<S: Shell> Host<S> {
    /// Activates the topmost Skydive overlay and secondary agent cursor.
    pub(super) fn start_skydive(&mut self) {
        if self.skydive_active {
            return;
        }
        self.skydive_active = true;
        self.agent_cursor.activate(self.human_pos(), None);
        self.dirty = true;
        self.shell.skydive_started();
    }

    /// Immediately halts an active Skydive session, drops pending synthetic
    /// input, clears overlay hit regions, and notifies the shell.
    pub(super) fn stop_skydive(&mut self, reason: StopReason) {
        self.skydive_active = false;
        self.skydive_types(false);
        self.skydive_pill.hovered = false;
        self.skydive_hit_regions.clear();
        self.agent_cursor.deactivate();
        self.kill_switch.reset();
        self.agent_queue
            .retain(|cmd| !matches!(cmd, Command::Input(_) | Command::Act { .. }));
        self.set_synthetic(false);
        self.dirty = true;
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
            self.agent_cursor = AgentCursorState {
                pos: Pos2::new(x as f32, y as f32),
                clicking,
                label,
                active,
            };
        }
    }

    /// Where the person's own pointer is, whatever the agent does.
    fn human_pos(&self) -> Pos2 {
        Pos2::new(self.human_pointer.x as f32, self.human_pointer.y as f32)
    }

    /// Where the person's cursor is drawn: `pointer`, except while Skydive
    /// moves that and draws a cursor of its own.
    pub(super) fn shown_cursor_pos(&self, pointer: Pos2) -> Pos2 {
        if self.skydive_active {
            self.human_pos()
        } else {
            pointer
        }
    }

    /// Hands motion over the overlay's controls to it; `true` if it took it.
    pub(super) fn skydive_takes_motion(&mut self, pos: Pos2) -> bool {
        if !self.skydive_active || self.synthetic {
            return false;
        }
        let inside = self.skydive_hit_regions.contains(pos);
        #[cfg(feature = "gpui")]
        if inside {
            self.send_to_skydive(Input::Motion { x: pos.x, y: pos.y });
        } else if self.skydive_pill.hovered {
            self.send_to_skydive(Input::Left);
        }
        self.skydive_pill.hovered = inside;
        inside
    }

    /// Hands a click on the overlay's controls to it; `true` if it took it.
    pub(super) fn skydive_takes_button(&mut self, button: u32, pressed: bool) -> bool {
        if !self.skydive_active || self.synthetic {
            return false;
        }
        let inside = self.skydive_hit_regions.contains(self.canvas_pos());
        if pressed {
            self.skydive_types(inside);
        }
        if !inside {
            return false;
        }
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
        let action = self.kill_switch.on_key(
            key.sym,
            key.mods,
            key.pressed,
            self.synthetic,
            self.skydive_active,
            Instant::now(),
        );
        match action {
            KillSwitchAction::None => return self.skydive_typed(key, keycode),
            KillSwitchAction::Stop(reason) => self.stop_skydive(reason),
            // Whoever opens it from the keyboard has something to ask.
            KillSwitchAction::Start => {
                self.start_skydive();
                self.skydive_types(true);
            }
        }
        if key.pressed {
            self.consumed_keys.insert(keycode);
        }
        true
    }

    /// The overlay and the agent's cursor, above windows, fullscreen apps
    /// and the chrome; empty while Skydive is off.
    pub(super) fn paint_skydive(&mut self, screen: Rect, time: f64) -> Pass {
        let active = self.skydive_active;
        let cursor = self.agent_cursor.clone();
        #[cfg(feature = "gpui")]
        self.fit_skydive(screen.size());
        #[cfg(feature = "gpui")]
        let windows = self
            .skydive_gpui
            .as_ref()
            .filter(|_| active)
            .map(gpui::Layer::pictures)
            .map(|p| p.windows)
            .unwrap_or_default();
        self.paint_only(screen, time, |shell, painter| {
            if !active {
                return;
            }
            #[cfg(feature = "gpui")]
            for pic in &windows {
                let rect = Rect::from_min_size(Pos2::ZERO, pic.size);
                painter.image(pic.texture, rect, Rect::WHOLE, Color32::WHITE);
            }
            if !cursor.active {
                return;
            }
            cursor.paint(painter);
            if let Some(label) = cursor.label.as_deref().filter(|label| !label.is_empty()) {
                shell.paint_agent_label(painter, cursor.pos, label);
            }
        })
    }
}
