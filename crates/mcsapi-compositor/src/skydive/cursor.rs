//! The agent's own cursor, drawn beside the person's.

use crate::egui;

/// State of the secondary visible cursor driven by synthetic input, tracked
/// independently of the user's physical pointer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentCursorState {
    /// Logical, output-relative position.
    pub pos: egui::Pos2,
    /// Whether a synthetic mouse button is currently pressed.
    pub clicking: bool,
    /// Optional short status label drawn beside the cursor.
    pub label: Option<String>,
    /// Whether the agent cursor is active and should be rendered.
    pub active: bool,
}

impl AgentCursorState {
    /// Activates the agent cursor at `pos` with an optional `label`.
    pub fn activate(&mut self, pos: egui::Pos2, label: Option<String>) {
        self.pos = pos;
        self.clicking = false;
        self.label = label;
        self.active = true;
    }

    /// Moves the agent cursor to `pos`.
    pub fn move_to(&mut self, pos: egui::Pos2) {
        self.pos = pos;
    }

    /// Updates whether the agent cursor is currently clicking.
    pub fn set_clicking(&mut self, clicking: bool) {
        self.clicking = clicking;
    }

    /// Deactivates the agent cursor and clears transient click/label state.
    pub fn deactivate(&mut self) {
        self.active = false;
        self.clicking = false;
        self.label = None;
    }
}

/// Paints the secondary visible agent cursor and optional click ring/label.
pub(crate) fn paint_agent_cursor(painter: &egui::Painter, cursor: &AgentCursorState) {
    if !cursor.active {
        return;
    }
    let at = cursor.pos;
    if cursor.clicking {
        painter.circle_stroke(
            at,
            14.0,
            egui::Stroke::new(
                2.5,
                egui::Color32::from_rgba_unmultiplied(14, 165, 233, 210),
            ),
        );
        painter.circle_filled(
            at,
            7.0,
            egui::Color32::from_rgba_unmultiplied(14, 165, 233, 85),
        );
    }

    let points = [
        (0.0, 0.0),
        (0.0, 17.0),
        (4.5, 13.0),
        (7.5, 19.5),
        (10.0, 18.5),
        (7.0, 12.0),
        (12.5, 12.0),
    ]
    .map(|(x, y)| at + egui::vec2(x, y))
    .to_vec();

    let fill = if cursor.clicking {
        egui::Color32::from_rgb(2, 132, 199)
    } else {
        egui::Color32::from_rgb(14, 165, 233)
    };
    painter.add(egui::Shape::convex_polygon(
        points.clone(),
        fill,
        egui::Stroke::NONE,
    ));
    painter.add(egui::Shape::closed_line(
        points,
        egui::Stroke::new(1.5, egui::Color32::WHITE),
    ));

    if let Some(label) = cursor.label.as_deref().filter(|s| !s.is_empty()) {
        let anchor = at + egui::vec2(16.0, 14.0);
        let font = egui::FontId::proportional(11.0);
        let galley = painter.layout_no_wrap(label.to_owned(), font, egui::Color32::WHITE);
        let bg = egui::Rect::from_min_size(anchor, galley.size() + egui::vec2(10.0, 4.0));
        painter.rect_filled(
            bg,
            4.0,
            egui::Color32::from_rgba_unmultiplied(12, 74, 110, 230),
        );
        painter.galley(anchor + egui::vec2(5.0, 2.0), galley, egui::Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_cursor_state_transitions() {
        let mut cursor = AgentCursorState::default();
        assert!(!cursor.active);
        assert!(!cursor.clicking);

        cursor.activate(egui::pos2(120.0, 240.0), Some("Skydive".into()));
        assert!(cursor.active);
        assert_eq!(cursor.pos, egui::pos2(120.0, 240.0));
        assert_eq!(cursor.label.as_deref(), Some("Skydive"));
        assert!(!cursor.clicking);

        cursor.move_to(egui::pos2(300.0, 400.0));
        cursor.set_clicking(true);
        assert_eq!(cursor.pos, egui::pos2(300.0, 400.0));
        assert!(cursor.clicking);

        cursor.deactivate();
        assert!(!cursor.active);
        assert!(!cursor.clicking);
        assert!(cursor.label.is_none());
    }
}
