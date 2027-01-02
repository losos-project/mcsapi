//! The GPUI app's windows, uploaded as textures for the chrome's painter.

mod access;
mod drew;
mod place;
mod told;

use std::collections::HashMap;
use std::io;
use std::time::Duration;

use smithay::reexports::calloop::{LoopHandle, ping};
use smithay_gpui::{Config, Event, Frame, Popup, Request, Runtime, WindowId};
use tracing::warn;

use self::access::Access;
use super::Host;
use mcsapi_canvas::{TextureId, Vec2};
use mcsapi_gl::{Current, Edge, Pixels, Texture};
use mcsapi_nearest::Nearest;
use mcsapi_scene::paint::Painter;
use mcsapi_shell::{GpuiApp, GpuiPicture, GpuiPictures, Shell};

/// The app's thread and a texture for each window it has drawn.
pub(super) struct Layer {
    runtime: Runtime,
    windows: HashMap<WindowId, Picture>,
    popups: HashMap<WindowId, Popup>,
    titles: HashMap<WindowId, String>,
    copied: Option<String>,
    access: Access,
    drew: Duration,
}

struct Picture {
    texture: Texture,
    id: TextureId,
    pixels: [u32; 2],
    size: Vec2,
}

impl Layer {
    /// Starts the app on an output of `size` logical pixels. Whatever the app
    /// does that wants drawing wakes the host's loop through a ping.
    pub(super) fn start<S: Shell + 'static>(
        app: GpuiApp,
        size: (i32, i32),
        events: &LoopHandle<'static, Host<S>>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (ping, source) = ping::make_ping()?;
        events.insert_source(source, |(), (), host| host.redraw.dirty = true)?;
        let mut config = Config::new(size.0.nearest(), size.1.nearest()).wake(move || ping.ping());
        if let Some(assets) = app.assets {
            config = config.assets(assets);
        }
        let runtime = Runtime::spawn(config, app.main).map_err(|e: io::Error| e.to_string())?;
        Ok(Self {
            runtime,
            windows: HashMap::new(),
            popups: HashMap::new(),
            titles: HashMap::new(),
            copied: None,
            access: Access::default(),
            drew: Duration::ZERO,
        })
    }

    /// The primary (non-popup) window opened by this GPUI app, if any.
    pub(super) fn primary_window(&self) -> Option<WindowId> {
        self.windows
            .keys()
            .copied()
            .filter(|id| !self.popups.contains_key(id))
            .min_by_key(|id| id.0)
            .or_else(|| self.windows.keys().copied().min_by_key(|id| id.0))
    }

    /// Sends one request to the GPUI app.
    pub(super) fn send(&self, request: Request) {
        self.runtime.send(request);
    }

    /// The pictures the shell may paint.
    pub(super) fn pictures(&self) -> GpuiPictures {
        GpuiPictures {
            handle: self.runtime.handle(),
            windows: self
                .windows
                .iter()
                .map(|(&window, p)| GpuiPicture {
                    window,
                    title: self.titles.get(&window).cloned().unwrap_or_default(),
                    texture: p.id,
                    size: p.size,
                    popup: self.popups.get(&window).copied(),
                })
                .collect(),
        }
    }

    /// What was copied in the app since the last call.
    pub(super) fn take_copied(&mut self) -> Option<String> {
        self.copied.take()
    }

    /// Takes what the app said since the last frame: new pictures go into
    /// textures, and every window that wants a frame gets its vblank now.
    /// Returns whether [`Layer::pictures`] changed. The shell built this
    /// frame's chrome from the old ones, so it needs another frame.
    pub(super) fn upload(&mut self, gl: &Current<'_>, painter: &mut Painter) -> bool {
        let mut tick = false;
        let mut changed = false;
        for event in self.runtime.events().collect::<Vec<_>>() {
            match event {
                Event::FrameWanted(_) => tick = true,
                Event::Opened {
                    window,
                    title,
                    popup,
                    ..
                } => {
                    self.titles.insert(window, title);
                    self.popups.extend(popup.map(|popup| (window, popup)));
                }
                Event::Title { window, title } => {
                    self.titles.insert(window, title);
                    changed = true;
                }
                Event::Drew(took) => self.drew += took,
                Event::Frame { window, frame } => {
                    changed |= self.store(gl, painter, window, &frame);
                }
                Event::Access { window, tree } => self.access.tell(window, tree),
                Event::Closed(window) => {
                    changed = true;
                    self.access.forget(window);
                    self.popups.remove(&window);
                    self.titles.remove(&window);
                    if let Some(picture) = self.windows.remove(&window) {
                        painter.free(gl, picture.id);
                    }
                }
                Event::Copied(text) => {
                    self.copied = Some(text);
                    changed = true;
                }
                Event::Cursor(_) => {}
            }
        }
        if tick {
            self.runtime.send(Request::Tick);
        }
        changed
    }

    /// Returns whether the window's picture is new or of another size.
    fn store(
        &mut self,
        gl: &Current<'_>,
        painter: &mut Painter,
        window: WindowId,
        frame: &Frame,
    ) -> bool {
        let pixels = [frame.width, frame.height];
        self.access.sized(window, pixels);
        let [width, height] = pixels.map(Nearest::nearest);
        let size = Vec2::new(width, height) / frame.scale;
        let shown = Pixels {
            size: pixels,
            rgba: &frame.rgba,
        };
        if let Some(picture) = self.windows.get_mut(&window).filter(|p| p.pixels == pixels) {
            let old = std::mem::replace(&mut picture.size, size);
            if let Err(error) = picture.texture.fill(gl, shown) {
                warn!(%error, "a GPUI window's picture could not be shown");
            }
            return old != size;
        }
        let texture = match Texture::new(gl, shown, Edge::Clamp) {
            Ok(texture) => texture,
            Err(error) => {
                warn!(%error, "a GPUI window's texture could not be made");
                return false;
            }
        };
        let old = self.windows.remove(&window);
        let id = old.map_or_else(TextureId::unique, |old| old.id);
        painter.keep(gl, id, texture);
        self.windows.insert(
            window,
            Picture {
                texture,
                id,
                pixels,
                size,
            },
        );
        true
    }
}
