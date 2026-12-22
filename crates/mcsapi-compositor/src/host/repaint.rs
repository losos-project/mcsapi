//! When the chrome wants another frame.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use mcsapi_canvas::Canvas;

/// When the soonest of the host's canvases wants to be drawn again. They
/// ask from inside a frame, for an animation's next step, and from other
/// threads, as when work the chrome waited on finishes.
#[derive(Clone, Debug, Default)]
pub(super) struct Repaint(Arc<Mutex<Option<Instant>>>);

impl Repaint {
    /// A canvas that asks here.
    pub(super) fn canvas(&self) -> Canvas {
        let due = self.0.clone();
        Canvas::new(move |wait| {
            // `Duration::MAX` and its like mean never.
            let Some(at) = Instant::now().checked_add(wait) else {
                return;
            };
            let mut due = due.lock().unwrap_or_else(PoisonError::into_inner);
            *due = Some(due.map_or(at, |due| due.min(at)));
        })
    }

    /// Whether a canvas wants drawing by `by`; if so the request is spent.
    /// One further off stays for its own tick.
    pub(super) fn take_due(&self, by: Instant) -> bool {
        let mut due = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        due.take_if(|at| *at <= by).is_some()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn requests_come_due_once() {
        let repaint = Repaint::default();
        let canvas = repaint.canvas();
        assert!(!repaint.take_due(Instant::now() + Duration::from_secs(3600)));
        canvas.request_repaint_after(Duration::from_secs(10));
        assert!(!repaint.take_due(Instant::now() + Duration::from_secs(5)));
        assert!(repaint.take_due(Instant::now() + Duration::from_secs(11)));
        assert!(!repaint.take_due(Instant::now() + Duration::from_secs(11)));
        // From another thread, as a worker asks.
        std::thread::spawn(move || canvas.request_repaint())
            .join()
            .unwrap();
        assert!(repaint.take_due(Instant::now()));
    }
}
