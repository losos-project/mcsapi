//! What happened since the last frame.

use mcsapi_nearest::Nearest;

use crate::{Id, Pos2, Rect, Vec2};

/// A button of the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button {
    /// The one that clicks.
    Left,
    /// The one that opens a menu.
    Right,
    /// The wheel.
    Middle,
}

/// Something that happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The pointer moved here.
    Moved(Pos2),
    /// It went somewhere that is not the canvas's.
    Left,
    /// A button went down or up.
    Button {
        /// Where the pointer was.
        at: Pos2,
        /// Which one.
        button: Button,
        /// Whether it went down.
        pressed: bool,
        /// When, in milliseconds on the pointer's own clock: a frame may
        /// come much later.
        time_ms: u32,
    },
    /// The wheel turned, or fingers moved; what is under them should move
    /// so far.
    Scrolled(Vec2),
    /// Text was pasted.
    Pasted(String),
    /// A screen reader or an agent clicked something by its name.
    Clicked(Id),
}

/// What a frame starts from.
#[derive(Clone, Debug)]
pub struct Input {
    /// The screen.
    pub screen: Rect,
    /// Seconds since some moment.
    pub time: f64,
    /// Physical pixels to a logical one.
    pub scale: f32,
    /// What happened since the last frame, in order.
    pub events: Vec<Event>,
}

impl Default for Input {
    fn default() -> Self {
        Self {
            screen: Rect::EVERYTHING,
            time: 0.0,
            scale: 1.0,
            events: Vec::new(),
        }
    }
}

/// A frame, as what is painted in it sees it.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// What it started from.
    pub input: Input,
    /// How many there were before it.
    pub number: u64,
    /// Seconds to move things by: since the last frame while they move, and
    /// one frame's worth when they start to.
    pub step: f32,
    /// Where the pointer is, if it is on the canvas.
    pub pointer: Option<Pos2>,
    /// When it last moved.
    pub moved: f64,
}

impl Frame {
    /// Seconds since the pointer moved.
    #[must_use]
    pub fn rested(&self) -> f32 {
        (self.input.time - self.moved).nearest()
    }

    /// The buttons that went down, or up, in this frame.
    pub fn buttons(&self, down: bool) -> impl Iterator<Item = (Button, Pos2)> {
        let events = self.input.events.iter();
        events.filter_map(move |event| match event {
            Event::Button {
                at,
                button,
                pressed,
                ..
            } if *pressed == down => Some((*button, *at)),
            _ => None,
        })
    }

    /// How far things under the wheel should move in this frame.
    #[must_use]
    pub fn scrolled(&self) -> Vec2 {
        let mut by = Vec2::ZERO;
        for event in &self.input.events {
            if let Event::Scrolled(more) = event {
                by += *more;
            }
        }
        by
    }
}
