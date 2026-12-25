//! What Skydive draws on the output.

use mcsapi_canvas::Rect;
#[cfg(feature = "gpui")]
use mcsapi_canvas::{Color32, Pos2};

use super::super::Host;
#[cfg(feature = "gpui")]
use super::super::gpui;
use mcsapi_scene::pass::Pass;
use mcsapi_shell::Shell;

impl<S: Shell> Host<S> {
    /// The overlay and the agent's cursor, above windows, fullscreen apps
    /// and the chrome; empty while Skydive is off.
    pub(in crate::host) fn paint_skydive(&mut self, screen: Rect, time: f64) -> Pass {
        let active = self.skydive.active;
        let cursor = self.skydive.cursor.clone();
        #[cfg(feature = "gpui")]
        self.fit_skydive(screen.size());
        #[cfg(feature = "gpui")]
        let windows = self
            .skydive
            .overlay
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
