//! The agent's own cursor, drawn beside the person's.

use mcsapi_canvas::{Color32, Painter, Pos2, Shape, Stroke, Vec2};

/// State of the secondary visible cursor driven by synthetic input, tracked
/// independently of the user's physical pointer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentCursorState {
    /// Logical, output-relative position.
    pub pos: Pos2,
    /// Whether a synthetic mouse button is currently pressed.
    pub clicking: bool,
    /// Optional short status label drawn beside the cursor.
    pub label: Option<String>,
    /// Whether the agent cursor is active and should be rendered.
    pub active: bool,
}

impl AgentCursorState {
    /// Activates the agent cursor at `pos` with an optional `label`.
    pub fn activate(&mut self, pos: Pos2, label: Option<String>) {
        self.pos = pos;
        self.clicking = false;
        self.label = label;
        self.active = true;
    }

    /// Moves the agent cursor to `pos`.
    pub fn move_to(&mut self, pos: Pos2) {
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

/// The arrow both cursors are.
pub(crate) struct Arrow {
    /// Where it points.
    pub(crate) tip: Pos2,
    /// Its colour, in a white line.
    pub(crate) fill: Color32,
}

impl Arrow {
    /// Its outline, from the tip.
    const OUTLINE: [Vec2; 7] = [
        Vec2::new(0.0, 0.0),
        Vec2::new(0.0, 17.0),
        Vec2::new(4.5, 13.0),
        Vec2::new(7.5, 19.5),
        Vec2::new(10.0, 18.5),
        Vec2::new(7.0, 12.0),
        Vec2::new(12.5, 12.0),
    ];

    /// Paints it.
    pub(crate) fn paint(&self, painter: &Painter) {
        let points = Self::OUTLINE.map(|by| self.tip + by).to_vec();
        painter.add(Shape::Polygon {
            points: points.clone(),
            fill: self.fill,
        });
        painter.add(Shape::Line {
            points,
            stroke: Stroke::new(1.5, Color32::WHITE),
            closed: true,
        });
    }
}

impl AgentCursorState {
    /// Paints the arrow, in a ring while it clicks.
    pub(crate) fn paint(&self, painter: &Painter) {
        let tip = self.pos;
        let sky = |alpha| Color32::from_rgba_unmultiplied(14, 165, 233, alpha);
        let fill = if self.clicking {
            painter.circle_stroke(tip, 14.0, Stroke::new(2.5, sky(210)));
            painter.circle_filled(tip, 7.0, sky(85));
            Color32::from_rgb(2, 132, 199)
        } else {
            sky(255)
        };
        Arrow { tip, fill }.paint(painter);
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

        cursor.activate(Pos2::new(120.0, 240.0), Some("Skydive".into()));
        assert!(cursor.active);
        assert_eq!(cursor.pos, Pos2::new(120.0, 240.0));
        assert_eq!(cursor.label.as_deref(), Some("Skydive"));
        assert!(!cursor.clicking);

        cursor.move_to(Pos2::new(300.0, 400.0));
        cursor.set_clicking(true);
        assert_eq!(cursor.pos, Pos2::new(300.0, 400.0));
        assert!(cursor.clicking);

        cursor.deactivate();
        assert!(!cursor.active);
        assert!(!cursor.clicking);
        assert!(cursor.label.is_none());
    }
}
