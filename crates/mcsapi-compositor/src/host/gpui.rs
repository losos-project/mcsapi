//! The GPUI app's windows, uploaded as textures for the chrome's painter.

use std::collections::HashMap;
use std::io;

use glow::HasContext as _;
use smithay::reexports::calloop::{LoopHandle, ping};
use smithay_gpui::{Config, Event, Frame, Request, Runtime, WindowId};
use tracing::warn;

use super::Host;
use crate::gpui_pictures::GpuiMain;
use crate::{GpuiPicture, GpuiPictures, Shell, egui};

/// The app's thread and a texture for each window it has drawn.
pub(super) struct Layer {
    runtime: Runtime,
    windows: HashMap<WindowId, Picture>,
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
        main: GpuiMain,
        size: (i32, i32),
        events: &LoopHandle<'static, Host<S>>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (ping, source) = ping::make_ping()?;
        events.insert_source(source, |(), (), host| host.dirty = true)?;
        let config = Config::new(size.0 as f32, size.1 as f32).wake(move || ping.ping());
        let runtime = Runtime::spawn(config, main).map_err(|e: io::Error| e.to_string())?;
        Ok(Self {
            runtime,
            windows: HashMap::new(),
        })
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
                    texture: p.id,
                    size: p.size,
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
                Event::Frame { window, frame } => self.store(gl, painter, window, &frame),
                Event::Closed(window) => {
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

/// Makes and fills the textures GPUI frames go in.
struct Textures<'a>(&'a glow::Context);

impl Textures<'_> {
    /// A texture of the frame's size, filled with it.
    ///
    /// # Safety
    ///
    /// A GL context must be current.
    unsafe fn make(&self, frame: &Frame) -> Result<glow::Texture, String> {
        let gl = self.0;
        // SAFETY: the caller guarantees a current context.
        unsafe {
            let texture = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            for (param, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, param, value as i32);
            }
            self.fill(texture, frame, true);
            Ok(texture)
        }
    }

    /// Uploads the frame, reallocating the texture when `allocate`.
    ///
    /// # Safety
    ///
    /// A GL context must be current, and `texture` its own.
    unsafe fn fill(&self, texture: glow::Texture, frame: &Frame, allocate: bool) {
        let gl = self.0;
        let [w, h] = [frame.width as i32, frame.height as i32];
        let data = glow::PixelUnpackData::Slice(Some(&frame.rgba));
        // SAFETY: the caller guarantees a current context and its texture.
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            if allocate {
                gl.tex_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    glow::RGBA as i32,
                    w,
                    h,
                    0,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    data,
                );
            } else {
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    0,
                    0,
                    w,
                    h,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    data,
                );
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }
}
