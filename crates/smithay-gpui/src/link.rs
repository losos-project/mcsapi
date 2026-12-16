//! The two channels between the compositor's thread and the app's.

use std::sync::Arc;
use std::sync::mpsc::Sender;

use crate::Event;

/// The app's end: events out, with a wake-up for the compositor's event loop.
#[derive(Clone)]
pub(crate) struct Link {
    events: Sender<Event>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl Link {
    pub(crate) fn new(events: Sender<Event>, wake: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self { events, wake }
    }

    /// Hands the compositor an event and wakes it. A compositor that has
    /// dropped its end is shutting down, so nobody needs the event.
    pub(crate) fn emit(&self, event: Event) {
        if self.events.send(event).is_ok() {
            (self.wake)();
        }
    }
}
