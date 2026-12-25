//! What Skydive draws on the output.

#[cfg(feature = "gpui")]
use mcsapi_canvas::Color32;
#[cfg(feature = "gpui")]
use mcsapi_canvas::Pos2;
use mcsapi_canvas::Rect;

#[cfg(feature = "gpui")]
use super::super::gpui;
use super::super::{Host, pass::Pass};
use crate::Shell;

impl<S: Shell> Host<S> {
    /// The overlay and the agent's cursor, above windows, fullscreen apps
    /// and the chrome; empty while Skydive is off.
    pub(in crate::host) fn paint_skydive(&mut self, screen: Rect, time: f64) -> Pass {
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
