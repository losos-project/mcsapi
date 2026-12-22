//! The GPUI app's windows, uploaded as textures for the chrome's painter.

use std::collections::HashMap;
use std::io;

use smithay::reexports::calloop::{LoopHandle, ping};
use smithay_gpui::{Config, Event, Frame, Popup, Request, Runtime, WindowId};
use tracing::warn;

use super::Host;
use crate::{GpuiApp, GpuiPicture, GpuiPictures, Shell, egui};
use textures::Textures;

mod textures;

/// The app's thread and a texture for each window it has drawn.
pub(super) struct Layer {
    runtime: Runtime,
    windows: HashMap<WindowId, Picture>,
    popups: HashMap<WindowId, Popup>,
    titles: HashMap<WindowId, String>,
}

struct Picture {
    texture: glow::Texture,
    id: egui::TextureId,
    pixels: [u32; 2],
    size: egui::Vec2,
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
        events.insert_source(source, |(), (), host| host.dirty = true)?;
        let mut config = Config::new(size.0 as f32, size.1 as f32).wake(move || ping.ping());
        if let Some(assets) = app.assets {
            config = config.assets(assets);
        }
        let runtime = Runtime::spawn(config, app.main).map_err(|e: io::Error| e.to_string())?;
        Ok(Self {
            runtime,
            windows: HashMap::new(),
            popups: HashMap::new(),
            titles: HashMap::new(),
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

    /// Takes what the app said since the last frame: new pictures go into
    /// textures, and every window that wants a frame gets its vblank now.
    pub(super) fn upload(&mut self, gl: &glow::Context, painter: &mut egui_glow::Painter) {
        let mut tick = false;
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
                }
                Event::Frame { window, frame } => self.store(gl, painter, window, &frame),
                Event::Closed(window) => {
                    self.popups.remove(&window);
                    self.titles.remove(&window);
                    if let Some(picture) = self.windows.remove(&window) {
                        painter.free_texture(picture.id);
                    }
                }
                _ => {}
            }
        }
        if tick {
            self.runtime.send(Request::Tick);
        }
    }

    fn store(
        &mut self,
        gl: &glow::Context,
        painter: &mut egui_glow::Painter,
        window: WindowId,
        frame: &Frame,
    ) {
        let pixels = [frame.width, frame.height];
        let size = egui::vec2(frame.width as f32, frame.height as f32) / frame.scale;
        if let Some(picture) = self.windows.get_mut(&window).filter(|p| p.pixels == pixels) {
            picture.size = size;
            // SAFETY: the frame's context is current, and the texture is its own.
            unsafe { Textures(gl).fill(picture.texture, frame, false) };
            return;
        }
        // SAFETY: as above.
        let texture = match unsafe { Textures(gl).make(frame) } {
            Ok(texture) => texture,
            Err(error) => return warn!(%error, "a GPUI window's texture could not be made"),
        };
        let id = match self.windows.remove(&window) {
            Some(old) => {
                painter.replace_native_texture(old.id, texture);
                old.id
            }
            None => painter.register_native_texture(texture),
        };
        self.windows.insert(
            window,
            Picture {
                texture,
                id,
                pixels,
                size,
            },
        );
    }
}
