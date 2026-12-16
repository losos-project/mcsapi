//! Applies the compositor's requests on the app's thread.

use std::rc::Rc;

use futures::StreamExt as _;
use futures::channel::mpsc::UnboundedReceiver;
use gpui::Platform;

use super::windows::Windows;
use crate::Request;

/// Reads requests as they arrive and hands each to its window, as a task on
/// GPUI's own executor so that it never runs inside a window update.
pub(crate) struct Pump {
    platform: Rc<dyn Platform>,
    windows: Rc<Windows>,
    requests: UnboundedReceiver<Request>,
}

impl Pump {
    pub(crate) fn new(
        platform: Rc<dyn Platform>,
        windows: Rc<Windows>,
        requests: UnboundedReceiver<Request>,
    ) -> Self {
        Self {
            platform,
            windows,
            requests,
        }
    }

    /// Runs until the compositor lets go of its end, then quits the app.
    pub(crate) async fn run(mut self) {
        while let Some(request) = self.requests.next().await {
            self.apply(request);
        }
        self.platform.quit();
    }

    fn apply(&self, request: Request) {
        match request {
            Request::Tick => self.windows.all().iter().for_each(|window| window.tick()),
            Request::Input { window, input } => {
                if let Some(window) = self.windows.get(window) {
                    window.input(&input);
                }
            }
            Request::Resize {
                window,
                width,
                height,
                scale,
            } => {
                if let Some(window) = self.windows.get(window) {
                    window.resize(width, height, scale);
                }
            }
            Request::Active { window, active } => {
                if let Some(window) = self.windows.get(window) {
                    window.set_active(active);
                }
            }
            Request::Close(window) => {
                if let Some(window) = self.windows.get(window) {
                    window.request_close();
                }
            }
        }
    }
}
