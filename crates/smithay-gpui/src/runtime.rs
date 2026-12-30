//! The compositor's handle on the app.

use std::io;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::thread::JoinHandle;
use std::time::Duration;

use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{App, Application, AssetSource};

use crate::link::Link;
use crate::platform::SmithayPlatform;
use crate::window::Surface;
use crate::{Event, Request};

/// How the app is started.
#[derive(Clone)]
pub struct Config {
    width: f32,
    height: f32,
    wake: Arc<dyn Fn() + Send + Sync>,
    assets: Option<Arc<dyn AssetSource>>,
}

impl Config {
    /// An app on an output of `width` by `height` logical pixels.
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            wake: Arc::new(|| {}),
            assets: None,
        }
    }

    /// Calls `wake` from the app's thread whenever an [`Event`] is waiting, so
    /// that the compositor's event loop can come and fetch it.
    #[must_use]
    pub fn wake(mut self, wake: impl Fn() + Send + Sync + 'static) -> Self {
        self.wake = Arc::new(wake);
        self
    }

    /// Where the app's icons and other assets are loaded from.
    #[must_use]
    pub fn assets(mut self, assets: Arc<dyn AssetSource>) -> Self {
        self.assets = Some(assets);
        self
    }
}

/// A cloneable way to send requests to the app, for code that does not own the
/// [`Runtime`], such as a shell.
#[derive(Clone, Debug)]
pub struct Handle(UnboundedSender<Request>);

impl Handle {
    /// Sends the app a request. Once the app has quit nobody reads it.
    pub fn send(&self, request: Request) {
        self.0.unbounded_send(request).ok();
    }
}

/// A GPUI app running on its own thread, drawing offscreen.
///
/// Dropping it quits the app and waits for its thread.
pub struct Runtime {
    requests: UnboundedSender<Request>,
    events: Receiver<Event>,
    thread: Option<JoinHandle<()>>,
}

impl Runtime {
    /// Loads the driver that every app in this process draws with from then
    /// on, for a host that has a say in which. Otherwise the first window
    /// loads it, and takes a GPU where there is one.
    ///
    /// # Errors
    ///
    /// Fails when neither Vulkan nor OpenGL finds a driver.
    pub fn load_driver() -> anyhow::Result<()> {
        Surface::load()
    }

    /// Starts the app; `main` runs on its thread, as the callback of
    /// `Application::run`.
    ///
    /// # Errors
    ///
    /// Fails when the operating system refuses the thread.
    pub fn spawn(config: Config, main: impl FnOnce(&mut App) + Send + 'static) -> io::Result<Self> {
        let (requests, request_rx) = unbounded();
        let (event_tx, events) = mpsc::channel();
        let link = Link::new(event_tx, config.wake);
        let thread = std::thread::Builder::new()
            .name("smithay-gpui".into())
            .spawn(move || {
                let platform = SmithayPlatform::new(config.width, config.height, link, request_rx);
                let mut app = Application::with_platform(Rc::new(platform));
                if let Some(assets) = config.assets {
                    app = app.with_assets(Shared(assets));
                }
                app.run(main);
            })?;
        Ok(Self {
            requests,
            events,
            thread: Some(thread),
        })
    }

    /// A handle that sends requests, and can be cloned and kept.
    #[must_use]
    pub fn handle(&self) -> Handle {
        Handle(self.requests.clone())
    }

    /// Sends the app a request. Once the app has quit nobody reads it.
    pub fn send(&self, request: Request) {
        self.handle().send(request);
    }

    /// Every event that has arrived and not been read.
    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        self.events.try_iter()
    }

    /// Waits up to `timeout` for the next event.
    #[must_use]
    pub fn wait(&self, timeout: Duration) -> Option<Event> {
        self.events.recv_timeout(timeout).ok()
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.requests.close_channel();
        if let Some(thread) = self.thread.take() {
            thread.join().ok();
        }
    }
}

/// Assets kept behind a shared pointer, as `Config` is cloned.
struct Shared(Arc<dyn AssetSource>);

impl AssetSource for Shared {
    fn load(&self, path: &str) -> anyhow::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        self.0.load(path)
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<gpui::SharedString>> {
        self.0.list(path)
    }
}
