//! What the compositor asks of a window.

use std::time::Instant;

use gpui::{
    DispatchEventResult, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ModifiersChangedEvent,
    Pixels, PlatformInput, RequestFrameOptions, Scene, ScrollDelta, ScrollEvent, ScrollSource,
    Size, TouchPhase, WindowBackgroundAppearance, point, px, size,
};

use super::{Geometry, Wanted, WindowState};
use crate::{Event, Input};

impl WindowState {
    /// Delivers a vblank: GPUI draws if it has anything new.
    pub(crate) fn tick(&self) {
        let wanted = self.wanted.replace(Wanted::No);
        if wanted == Wanted::No {
            return;
        }
        if self.resized.take() {
            self.tell_size();
        }
        let everything = wanted == Wanted::Everything;
        self.callbacks.request_frame.with(|frame| {
            frame(RequestFrameOptions {
                require_presentation: everything,
                force_render: everything,
                ..RequestFrameOptions::default()
            });
        });
    }

    /// Delivers one input event.
    pub(crate) fn input(&self, input: &Input) {
        let modifiers = self.modifiers.get();
        let event = match input {
            Input::Key {
                key,
                text,
                pressed,
                repeat,
            } => {
                let keystroke = Keystroke {
                    modifiers,
                    key: key.clone(),
                    key_char: text.clone(),
                };
                Some(if *pressed {
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke,
                        is_held: *repeat,
                        prefer_character_input: false,
                    })
                } else {
                    PlatformInput::KeyUp(KeyUpEvent { keystroke })
                })
            }
            Input::Text(text) => {
                self.insert(text);
                None
            }
            Input::Modifiers(held) => {
                self.modifiers.set(held.to_gpui());
                Some(PlatformInput::ModifiersChanged(ModifiersChangedEvent {
                    modifiers: held.to_gpui(),
                    capslock: gpui::Capslock::default(),
                }))
            }
            Input::Scroll { dx, dy, lines } => {
                let delta = if *lines {
                    ScrollDelta::Lines(point(*dx, *dy))
                } else {
                    ScrollDelta::Pixels(point(px(*dx), px(*dy)))
                };
                Some(PlatformInput::Scroll(ScrollEvent {
                    position: self.pointer.borrow().position(),
                    delta,
                    modifiers,
                    touch_phase: TouchPhase::Moved,
                    source: ScrollSource::Pointer,
                }))
            }
            _ => self.pointer.borrow_mut().event(input, modifiers),
        };
        self.track_hover(input);
        let Some(event) = event else { return };
        let typed = match &event {
            PlatformInput::KeyDown(key) if modifiers.is_subset_of(&Modifiers::shift()) => {
                key.keystroke.key_char.clone()
            }
            _ => None,
        };
        let result = self
            .callbacks
            .input
            .with(|deliver| -> DispatchEventResult { deliver(event) });
        // A key no binding took is text for the focused field.
        if let Some(text) = typed.filter(|_| result.is_none_or(|r| r.propagate)) {
            self.insert(&text);
        }
    }

    /// Puts `text` into the focused field, if there is one.
    fn insert(&self, text: &str) {
        // Taken while it runs: it may redraw, which sets another.
        let handler = self.handler.borrow_mut().take();
        if let Some(mut handler) = handler {
            handler.replace_text_in_range(None, text);
            self.handler.borrow_mut().get_or_insert(handler);
        }
    }

    fn track_hover(&self, input: &Input) {
        let hovered = match input {
            Input::Motion { .. } => true,
            Input::Left => false,
            _ => return,
        };
        if self.hovered.replace(hovered) != hovered {
            self.callbacks.hover.with(|changed| changed(hovered));
        }
    }

    /// Gives the window another size or scale and has it redrawn.
    pub(crate) fn resize(&self, width: f32, height: f32, scale: f32) {
        let size: Size<Pixels> = size(px(width), px(height));
        self.geometry.set(Geometry { size, scale });
        self.tell_size();
        self.want_frame(true);
    }

    /// Resizes the window for the app. It asks while it draws, when it cannot
    /// be told of the new size yet.
    pub(crate) fn resize_later(&self, size: Size<Pixels>) {
        let scale = self.geometry.get().scale;
        self.geometry.set(Geometry { size, scale });
        self.resized.set(true);
        self.want_frame(true);
    }

    fn tell_size(&self) {
        let Geometry { size, scale } = self.geometry.get();
        self.callbacks.resize.with(|resized| resized(size, scale));
    }

    /// Moves keyboard focus to or from the window.
    pub(crate) fn set_active(&self, active: bool) {
        if self.active.replace(active) != active {
            self.callbacks.active.with(|changed| changed(active));
        }
    }

    /// Closes the window unless the app vetoes it.
    pub(crate) fn request_close(&self) {
        let veto = self
            .callbacks
            .should_close
            .with(|ask| !ask())
            .unwrap_or(false);
        if !veto && let Some(close) = self.callbacks.close.take() {
            close();
        }
    }

    /// Draws the scene GPUI built and hands the picture to the compositor.
    pub(crate) fn paint(&self, scene: &Scene) {
        let geometry = self.geometry.get();
        let device = geometry.size.to_device_pixels(geometry.scale);
        let mut surface = self.surface.borrow_mut();
        let since = Instant::now();
        let drawn = match self.background.get() {
            WindowBackgroundAppearance::Opaque => surface.draw(scene, device, geometry.scale),
            _ => surface.draw_see_through(scene, device, geometry.scale),
        };
        self.link.emit(Event::Drew(since.elapsed()));
        match drawn {
            Ok(frame) => self.link.emit(Event::Frame {
                window: self.id,
                frame,
            }),
            Err(error) => tracing::error!(%error, "drawing a window failed"),
        }
    }

    /// Records a new title and tells the compositor.
    pub(crate) fn rename(&self, title: &str) {
        title.clone_into(&mut self.title.borrow_mut());
        self.link.emit(Event::Title {
            window: self.id,
            title: title.to_owned(),
        });
    }

    /// Asks for the first frame once GPUI has registered its callbacks.
    pub(crate) fn first_frame(&self) {
        self.want_frame(true);
    }
}
