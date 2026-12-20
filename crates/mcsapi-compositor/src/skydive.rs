//! Compositor primitives for real-time desktop computer-use overlays:
//! click-through hit-test regions, a secondary visible agent cursor, clean
//! overlay-excluded frame capture requests, and a human-only kill-switch.

use std::time::{Duration, Instant};

use mcsapi::Geometry;
use smithay::input::keyboard::Keysym;

use crate::{Modifiers, egui};

/// Maximum interval between two physical Escape presses to trigger the
/// double-Escape kill-switch.
pub const DOUBLE_ESC_WINDOW: Duration = Duration::from_millis(400);

/// Why an active Skydive session was stopped by the compositor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopReason {
    /// Two physical Escape presses within [`DOUBLE_ESC_WINDOW`].
    DoubleEsc,
    /// The user clicked the overlay's Stop button.
    StopButton,
    /// The user pressed the global Skydive toggle hotkey.
    Hotkey,
    /// Stopped explicitly through a compositor command.
    Api,
}

/// What the compositor-enforced kill-switch decided for a key event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KillSwitchAction {
    /// Key was not a kill-switch or toggle trigger.
    None,
    /// Physical toggle hotkey pressed while inactive.
    Start,
    /// Physical kill-switch or toggle hotkey pressed while active.
    Stop(StopReason),
}

/// A frame capture request queued for the next rendered frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CaptureRequest {
    /// Caller-chosen request identifier passed back to [`crate::Shell::captured`].
    pub id: u64,
    /// When `true`, read back the frame before compositing the Skydive
    /// overlay and agent cursor so the capture shows only the underlying
    /// desktop and applications.
    pub exclude_overlay: bool,
}

impl CaptureRequest {
    /// Creates a new capture request.
    #[must_use]
    pub const fn new(id: u64, exclude_overlay: bool) -> Self {
        Self {
            id,
            exclude_overlay,
        }
    }
}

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

/// Interactive rectangles reported by the topmost Skydive overlay.
///
/// Pointer events inside any rectangle are routed to the overlay (e.g. a
/// floating Stop button or input pill); pointer events outside all rectangles
/// pass straight through to underlying windows and shell chrome.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HitRegions {
    rects: Vec<egui::Rect>,
}

impl HitRegions {
    /// Creates a new hit-region set from logical rectangles.
    #[must_use]
    pub fn new(rects: Vec<egui::Rect>) -> Self {
        Self { rects }
    }

    /// Builds hit regions from integer logical geometries.
    #[must_use]
    pub fn from_geometries(geometries: &[Geometry]) -> Self {
        let rects = geometries
            .iter()
            .filter(|g| g.size.w > 0 && g.size.h > 0)
            .map(|g| {
                egui::Rect::from_min_size(
                    egui::pos2(g.loc.x as f32, g.loc.y as f32),
                    egui::vec2(g.size.w as f32, g.size.h as f32),
                )
            })
            .collect();
        Self { rects }
    }

    /// Replaces the current interactive rectangles.
    pub fn set(&mut self, rects: Vec<egui::Rect>) {
        self.rects = rects;
    }

    /// Removes all interactive rectangles (full click-through).
    pub fn clear(&mut self) {
        self.rects.clear();
    }

    /// Whether `pos` falls inside an interactive overlay rectangle.
    #[must_use]
    pub fn contains(&self, pos: egui::Pos2) -> bool {
        self.rects.iter().any(|rect| rect.contains(pos))
    }

    /// The current interactive rectangles.
    #[must_use]
    pub fn rects(&self) -> &[egui::Rect] {
        &self.rects
    }

    /// Whether there are no interactive rectangles.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rects.is_empty()
    }
}

/// Compositor-enforced human-only kill-switch and toggle detector.
///
/// Only physical seat keyboard events are evaluated; synthetic events injected
/// by automation or accessibility clients are always ignored.
#[derive(Clone, Debug, Default)]
pub struct KillSwitch {
    last_esc: Option<Instant>,
    toggle_hotkey: Option<(Keysym, Modifiers)>,
}

impl KillSwitch {
    /// Creates a kill-switch with an optional global toggle hotkey.
    #[must_use]
    pub const fn new(toggle_hotkey: Option<(Keysym, Modifiers)>) -> Self {
        Self {
            last_esc: None,
            toggle_hotkey,
        }
    }

    /// Updates the global toggle hotkey.
    pub fn set_hotkey(&mut self, hotkey: Option<(Keysym, Modifiers)>) {
        self.toggle_hotkey = hotkey;
    }

    /// Resets any pending double-Escape timing state.
    pub fn reset(&mut self) {
        self.last_esc = None;
    }

    /// Evaluates one keyboard event at `now`.
    ///
    /// Synthetic events always return [`KillSwitchAction::None`].
    pub fn on_key(
        &mut self,
        sym: Keysym,
        mods: Modifiers,
        pressed: bool,
        synthetic: bool,
        active: bool,
        now: Instant,
    ) -> KillSwitchAction {
        if synthetic || !pressed {
            return KillSwitchAction::None;
        }

        if let Some((hotkey_sym, hotkey_mods)) = self.toggle_hotkey
            && sym == hotkey_sym
            && mods == hotkey_mods
        {
            self.last_esc = None;
            return if active {
                KillSwitchAction::Stop(StopReason::Hotkey)
            } else {
                KillSwitchAction::Start
            };
        }

        if active && sym == Keysym::Escape && mods == Modifiers::default() {
            if let Some(prev) = self.last_esc
                && now.saturating_duration_since(prev) <= DOUBLE_ESC_WINDOW
            {
                self.last_esc = None;
                return KillSwitchAction::Stop(StopReason::DoubleEsc);
            }
            self.last_esc = Some(now);
            return KillSwitchAction::None;
        }

        self.last_esc = None;
        KillSwitchAction::None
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
    fn hit_regions_route_inside_and_pass_through_outside() {
        let pill = egui::Rect::from_min_size(egui::pos2(500.0, 20.0), egui::vec2(200.0, 44.0));
        let stop = egui::Rect::from_min_size(egui::pos2(710.0, 20.0), egui::vec2(80.0, 44.0));
        let mut regions = HitRegions::new(vec![pill, stop]);

        assert!(regions.contains(egui::pos2(550.0, 40.0)));
        assert!(regions.contains(egui::pos2(750.0, 30.0)));
        assert!(!regions.contains(egui::pos2(100.0, 100.0)));
        assert!(!regions.contains(egui::pos2(705.0, 40.0)));

        regions.clear();
        assert!(regions.is_empty());
        assert!(!regions.contains(egui::pos2(550.0, 40.0)));
    }

    #[test]
    fn hit_regions_ignore_non_positive_geometries() {
        let regions = HitRegions::from_geometries(&[
            Geometry::new((10, 20).into(), (100, 50).into()),
            Geometry::new((0, 0).into(), (0, 50).into()),
            Geometry::new((0, 0).into(), (50, 0).into()),
        ]);
        assert_eq!(regions.rects().len(), 1);
        assert!(regions.contains(egui::pos2(50.0, 40.0)));
        assert!(!regions.contains(egui::pos2(5.0, 5.0)));
    }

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

    #[test]
    fn capture_request_preserves_exclude_overlay_flag() {
        let clean = CaptureRequest::new(7, true);
        let full = CaptureRequest::new(8, false);
        assert_eq!(clean.id, 7);
        assert!(clean.exclude_overlay);
        assert_eq!(full.id, 8);
        assert!(!full.exclude_overlay);
    }

    #[test]
    fn double_esc_triggers_only_for_physical_presses_within_window() {
        let mut ks = KillSwitch::new(None);
        let t0 = Instant::now();
        let none = Modifiers::default();

        // Synthetic Escape presses never trigger the kill-switch.
        assert_eq!(
            ks.on_key(Keysym::Escape, none, true, true, true, t0),
            KillSwitchAction::None
        );
        assert_eq!(
            ks.on_key(
                Keysym::Escape,
                none,
                true,
                true,
                true,
                t0 + Duration::from_millis(50)
            ),
            KillSwitchAction::None
        );

        // First physical Escape arms the detector; release is ignored.
        assert_eq!(
            ks.on_key(Keysym::Escape, none, true, false, true, t0),
            KillSwitchAction::None
        );
        assert_eq!(
            ks.on_key(
                Keysym::Escape,
                none,
                false,
                false,
                true,
                t0 + Duration::from_millis(20)
            ),
            KillSwitchAction::None
        );
        // Second physical Escape within 400ms triggers DoubleEsc stop.
        assert_eq!(
            ks.on_key(
                Keysym::Escape,
                none,
                true,
                false,
                true,
                t0 + Duration::from_millis(350)
            ),
            KillSwitchAction::Stop(StopReason::DoubleEsc)
        );

        // After stopping, a slow pair (> 400ms) does not trigger.
        let t1 = t0 + Duration::from_secs(2);
        assert_eq!(
            ks.on_key(Keysym::Escape, none, true, false, true, t1),
            KillSwitchAction::None
        );
        assert_eq!(
            ks.on_key(
                Keysym::Escape,
                none,
                true,
                false,
                true,
                t1 + Duration::from_millis(450)
            ),
            KillSwitchAction::None
        );

        // An intervening key cancels the pending first Escape.
        let t2 = t1 + Duration::from_secs(2);
        assert_eq!(
            ks.on_key(Keysym::Escape, none, true, false, true, t2),
            KillSwitchAction::None
        );
        assert_eq!(
            ks.on_key(
                Keysym::a,
                none,
                true,
                false,
                true,
                t2 + Duration::from_millis(50)
            ),
            KillSwitchAction::None
        );
        assert_eq!(
            ks.on_key(
                Keysym::Escape,
                none,
                true,
                false,
                true,
                t2 + Duration::from_millis(100)
            ),
            KillSwitchAction::None
        );

        // Inactive sessions ignore double-Esc.
        let t3 = t2 + Duration::from_secs(2);
        assert_eq!(
            ks.on_key(Keysym::Escape, none, true, false, false, t3),
            KillSwitchAction::None
        );
        assert_eq!(
            ks.on_key(
                Keysym::Escape,
                none,
                true,
                false,
                false,
                t3 + Duration::from_millis(100)
            ),
            KillSwitchAction::None
        );
    }

    #[test]
    fn toggle_hotkey_starts_and_stops_for_physical_input_only() {
        let hotkey_mods = Modifiers {
            logo: true,
            shift: true,
            ctrl: false,
            alt: false,
        };
        let mut ks = KillSwitch::new(Some((Keysym::space, hotkey_mods)));
        let now = Instant::now();

        // Synthetic hotkey is ignored.
        assert_eq!(
            ks.on_key(Keysym::space, hotkey_mods, true, true, false, now),
            KillSwitchAction::None
        );
        // Physical hotkey starts when inactive and stops when active.
        assert_eq!(
            ks.on_key(Keysym::space, hotkey_mods, true, false, false, now),
            KillSwitchAction::Start
        );
        assert_eq!(
            ks.on_key(Keysym::space, hotkey_mods, true, false, true, now),
            KillSwitchAction::Stop(StopReason::Hotkey)
        );
    }
}
