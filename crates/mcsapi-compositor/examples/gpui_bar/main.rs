//! A bar drawn by GPUI inside the compositor, with no Wayland client.
//!
//! The compositor starts a GPUI app with `Compositor::gpui`. Its window is
//! drawn offscreen (see `smithay-gpui`) and arrives here as a texture, which
//! the chrome paints along the top edge; pointer events over it go back to the
//! app as requests. Windows of Wayland clients tile under it.
//!
//! ```console
//! $ cargo run -p mcsapi-compositor --features gpui --example gpui_bar -- foot
//! ```

use std::collections::BTreeMap;

use mcsapi::{Geometry, WindowId};
use mcsapi_compositor::smithay_gpui::{Button, Handle, Input, Request};
use mcsapi_compositor::{Compositor, Edges, GpuiPicture, GpuiPictures, Placement, Shell, egui};

mod bar;

use bar::{Bar, open_bar};

/// Wayland windows side by side under the bar; the bar is the GPUI window.
struct Shelf {
    windows: BTreeMap<WindowId, String>,
    next: u64,
    size: (i32, i32),
    bar: Option<(GpuiPicture, Handle)>,
    pointer_over_bar: bool,
}

impl Shell for Shelf {
    fn map_window(&mut self, app_id: &str, _title: &str) -> WindowId {
        self.next += 1;
        let id = WindowId::new(self.next).expect("IDs start at 1");
        self.windows.insert(id, app_id.to_owned());
        id
    }

    fn unmap_window(&mut self, window: WindowId) {
        self.windows.remove(&window);
    }

    fn set_output(&mut self, size: (i32, i32)) {
        self.size = size;
        if let Some((picture, handle)) = &self.bar {
            handle.send(Request::Resize {
                window: picture.window,
                width: size.0 as f32,
                height: Bar::height(),
                scale: 1.0,
            });
        }
    }

    fn focused(&self) -> Option<WindowId> {
        self.windows.keys().next_back().copied()
    }

    fn placements(&self) -> Vec<Placement> {
        let count = self.windows.len().max(1) as i32;
        let width = self.size.0 / count;
        self.windows
            .keys()
            .zip(0..)
            .map(|(&window, at)| {
                let frame = Geometry::new(
                    (at * width, Bar::height_px()).into(),
                    (width, self.size.1 - Bar::height_px()).into(),
                );
                Placement {
                    window,
                    frame,
                    client: frame,
                    focused: Some(window) == self.focused(),
                    tiled: Edges::ALL,
                    maximized: false,
                    motion: None,
                }
            })
            .collect()
    }

    fn gpui_pictures(&mut self, pictures: &GpuiPictures) {
        self.bar = pictures
            .windows
            .first()
            .map(|picture| (picture.clone(), pictures.handle.clone()));
    }

    /// The app's frames wake the compositor themselves, so a still bar costs
    /// no drawing at all.
    fn needs_frame(&mut self) -> bool {
        false
    }

    fn chrome_wants_pointer(&self, at: (i32, i32)) -> bool {
        self.bar
            .as_ref()
            .is_some_and(|(picture, _)| at.0 >= 0 && at.1 >= 0 && (at.1 as f32) < picture.size.y)
    }

    fn chrome(&mut self, ui: &mut egui::Ui, _elapsed_ms: u32) {
        let Some((picture, handle)) = &self.bar else {
            return;
        };
        let area = egui::Rect::from_min_size(egui::Pos2::ZERO, picture.size);
        let full = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter()
            .image(picture.texture, area, full, egui::Color32::WHITE);
        let window = picture.window;
        let send = |input| handle.send(Request::Input { window, input });
        ui.input(|input| {
            let over = input.pointer.latest_pos().filter(|at| area.contains(*at));
            match over {
                Some(at) => send(Input::Motion { x: at.x, y: at.y }),
                None if self.pointer_over_bar => send(Input::Left),
                None => {}
            }
            self.pointer_over_bar = over.is_some();
            if over.is_some() {
                for (pressed, taken) in [
                    (
                        true,
                        input.pointer.button_pressed(egui::PointerButton::Primary),
                    ),
                    (
                        false,
                        input.pointer.button_released(egui::PointerButton::Primary),
                    ),
                ] {
                    if taken {
                        send(Input::Button {
                            button: Button::Left,
                            pressed,
                        });
                    }
                }
            }
        });
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let shell = Shelf {
        windows: BTreeMap::new(),
        next: 0,
        size: (1280, 800),
        bar: None,
        pointer_over_bar: false,
    };
    let mut compositor = Compositor::new(shell)
        .title("mcsapi: GPUI inside the compositor")
        .gpui(open_bar);
    for app in std::env::args().skip(1) {
        compositor = compositor.launch(app);
    }
    compositor.run()
}
