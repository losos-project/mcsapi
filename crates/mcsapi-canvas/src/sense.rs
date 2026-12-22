//! What the pointer is on.

use crate::{Button, Event, Id, Order, Pos2, Rect};

/// What the pointer does to something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Touch {
    /// It is on it, and on nothing over it.
    pub over: bool,
    /// The left button went down on it and is still down.
    pub held: bool,
    /// It was clicked in this frame.
    pub clicked: bool,
}

impl Touch {
    /// Whether the pointer is its: on it, or pressed on it before.
    #[must_use]
    pub fn owns(self) -> bool {
        self.over || self.held
    }
}

/// Something that wants to know about the pointer.
#[derive(Clone, Copy, Debug)]
struct Zone {
    id: Id,
    order: Order,
    rect: Rect,
}

/// A press that is not over.
#[derive(Clone, Copy, Debug)]
struct Press {
    on: Option<Zone>,
    at: Pos2,
    time_ms: u32,
    /// The pointer went too far for a click.
    dragged: bool,
}

/// Follows the pointer over the zones. Which one it is on is decided by
/// where they were in the frame before, once all of that was painted.
#[derive(Debug, Default)]
pub(crate) struct Senses {
    before: Vec<Zone>,
    now: Vec<Zone>,
    over: Option<Zone>,
    press: Option<Press>,
    clicked: Vec<Id>,
}

impl Senses {
    /// The longest a click takes, in milliseconds.
    const CLICK: u32 = 800;
    /// The furthest the pointer goes in one.
    const STILL: f32 = 6.0;

    /// The topmost zone at `at`.
    fn under(&self, at: Pos2) -> Option<Zone> {
        let there = self.before.iter().filter(|zone| zone.rect.contains(at));
        there.max_by_key(|zone| zone.order).copied()
    }

    /// Starts a frame with what happened before it.
    pub(crate) fn start(&mut self, events: &[Event], pointer: Option<Pos2>) {
        self.before = std::mem::take(&mut self.now);
        self.clicked.clear();
        for event in events {
            match event {
                Event::Moved(at) => self.drag(*at),
                Event::Button {
                    at,
                    button: Button::Left,
                    pressed: true,
                    time_ms,
                } => {
                    self.press = Some(Press {
                        on: self.under(*at),
                        at: *at,
                        time_ms: *time_ms,
                        dragged: false,
                    });
                }
                Event::Button {
                    at,
                    button: Button::Left,
                    pressed: false,
                    time_ms,
                } => {
                    self.drag(*at);
                    self.release(*at, *time_ms);
                }
                Event::Clicked(id) => self.clicked.push(*id),
                _ => {}
            }
        }
        self.over = pointer.and_then(|at| self.under(at));
    }

    fn drag(&mut self, to: Pos2) {
        if let Some(press) = &mut self.press {
            press.dragged |= press.at.distance(to) > Self::STILL;
        }
    }

    fn release(&mut self, at: Pos2, time_ms: u32) {
        let Some(press) = self.press.take() else {
            return;
        };
        let quick = time_ms.wrapping_sub(press.time_ms) <= Self::CLICK;
        let on = press.on.filter(|_| quick && !press.dragged);
        let same = |zone: &Zone| self.under(at).is_some_and(|under| under.id == zone.id);
        self.clicked.extend(on.filter(same).map(|zone| zone.id));
    }

    /// Notes a zone, over those of its layer noted before, and says what the
    /// pointer does to it.
    pub(crate) fn sense(&mut self, id: Id, order: Order, rect: Rect) -> Touch {
        self.now.push(Zone { id, order, rect });
        let is = |zone: Option<Zone>| zone.is_some_and(|zone| zone.id == id);
        Touch {
            over: is(self.over),
            held: is(self.press.and_then(|press| press.on)),
            clicked: self.clicked.contains(&id),
        }
    }

    /// Whether the pointer is something's that floats over the chrome, or
    /// was pressed on anything.
    pub(crate) fn wants_pointer(&self, at: Pos2) -> bool {
        let zones = [&self.before, &self.now];
        let mut floating = zones.into_iter().flatten();
        self.press.is_some_and(|press| press.on.is_some())
            || floating.any(|zone| zone.order > Order::Background && zone.rect.contains(at))
    }
}
