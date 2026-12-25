//! What the compositor asks of the shell: windows, keys, painting and pacing.

use std::time::Duration;

use mcsapi::{WindowId, WorkspaceId};
use mcsapi_compositor::{
    Blur, Command, KeyInput, KeyRoute, Keysym, Modifier, OutputTiming, Placement, Shell,
    WindowHint, WorkspaceInfo,
    canvas::{Canvas, Painter, Rect},
};

use super::Tiling;

impl Shell for Tiling {
    fn map_window(&mut self, app_id: &str, title: &str) -> WindowId {
        self.next += 1;
        let id = WindowId::new(self.next).expect("IDs start at 1");
        self.desktop.insert(id).expect("fresh IDs are unique");
        let label = if title.is_empty() { app_id } else { title };
        self.titles.insert(id, label.to_owned());
        id
    }

    fn unmap_window(&mut self, window: WindowId) {
        let _ = self.desktop.remove(window);
        self.titles.remove(&window);
    }

    fn set_output(&mut self, size: (i32, i32)) {
        self.size = size;
    }

    fn focused(&self) -> Option<WindowId> {
        self.desktop.active().focused()
    }

    fn placements(&self) -> Vec<Placement> {
        self.arranged()
    }

    fn set_title(&mut self, window: WindowId, title: &str) {
        self.titles.insert(window, title.to_owned());
    }

    // A real shell would float dialogs over their parent and show icons in a
    // task list; this one only logs what clients say.
    fn window_hint(&mut self, window: WindowId, hint: WindowHint) {
        tracing::info!(?window, ?hint, "window hint");
    }

    fn bell(&mut self, window: Option<WindowId>) {
        tracing::info!(?window, "bell");
    }

    fn idle_inhibited(&mut self, inhibited: bool) {
        tracing::info!(inhibited, "idle inhibited");
    }

    fn session_locked(&mut self, locked: bool) {
        tracing::info!(locked, "session locked");
    }

    fn workspaces(&self) -> Vec<WorkspaceInfo> {
        let active = self.desktop.active().id();
        self.desktop
            .workspaces()
            .map(|w| {
                let n = w.id().get().to_string();
                WorkspaceInfo::new(n.clone(), n, w.id() == active)
            })
            .collect()
    }

    fn activate_workspace(&mut self, id: &str) {
        if let Some(ws) = id.parse().ok().and_then(WorkspaceId::new) {
            let _ = self.desktop.switch_to(ws);
        }
    }

    fn client_request(&mut self, window: WindowId, request: mcsapi_compositor::ClientRequest) {
        tracing::info!(?window, ?request, "client request");
    }

    fn focus(&mut self, window: WindowId) {
        let _ = self.desktop.focus(window);
    }

    fn pointer_down(&mut self, at: (i32, i32), _time_ms: u64) -> mcsapi_compositor::Press {
        if let Some(p) = self.placements().into_iter().find(|p| {
            let g = p.frame;
            at.0 >= g.loc.x
                && at.1 >= g.loc.y
                && at.0 < g.loc.x + g.size.w
                && at.1 < g.loc.y + g.size.h
        }) {
            let _ = self.desktop.focus(p.window);
        }
        mcsapi_compositor::Press::Client
    }

    fn key(&mut self, key: &KeyInput) -> KeyRoute {
        if !key.mods.holds(Modifier::Logo) {
            return KeyRoute::Client;
        }
        if !key.pressed {
            return KeyRoute::Consume;
        }
        match key.sym {
            Keysym::Return => self.commands.push(Command::Launch("foot".into())),
            Keysym::j => {
                self.desktop.focus_next();
            }
            Keysym::k => {
                self.desktop.focus_previous();
            }
            Keysym::space => self.desktop.promote_focused(),
            Keysym::b => self.blur = !self.blur,
            Keysym::l => self.low_power = !self.low_power,
            Keysym::q => {
                if let Some(w) = self.focused() {
                    self.commands.push(Command::Close(w));
                }
            }
            Keysym::Escape => self.commands.push(Command::Quit),
            sym => {
                let digit = sym.key_char().and_then(|c| c.to_digit(10));
                if let Some(ws) = digit.and_then(|d| WorkspaceId::new(d.into())) {
                    let _ = self.desktop.switch_to(ws);
                }
            }
        }
        KeyRoute::Consume
    }

    fn paint_background(&mut self, painter: &Painter, screen: Rect) {
        painter.rect_filled(screen, 0.0, self.theme.background);
    }

    fn paint_decoration(&mut self, painter: &Painter, p: &Placement) {
        self.title_bar(painter, p);
    }

    fn chrome(&mut self, canvas: &Canvas, _elapsed_ms: u32) {
        self.paint_dock(canvas);
    }

    fn blur_regions(&self) -> Vec<Blur> {
        if !self.blur {
            return Vec::new();
        }
        vec![Blur {
            area: self.dock(),
            corner_radius: 16,
            strength: 6,
        }]
    }

    fn frame_interval(&self, timing: &OutputTiming) -> Duration {
        if self.low_power {
            timing.interval_for(30)
        } else {
            timing.refresh_interval()
        }
    }

    fn take_commands(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.commands)
    }
}
