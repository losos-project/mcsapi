//! The compositor's side of a test, and the views it draws.

use std::time::Duration;

use gpui::App;
use smithay_gpui::{Button, Config, Event, Frame, Input, Request, Runtime, WindowId};

pub mod field;
pub mod views;

/// The compositor's side of a test: answers every `FrameWanted` with a tick.
pub struct Compositor {
    pub runtime: Runtime,
}

impl Compositor {
    pub fn start(main: impl FnOnce(&mut App) + Send + 'static) -> Self {
        let runtime = Runtime::spawn(Config::new(640.0, 480.0), main).expect("a thread");
        Self { runtime }
    }

    pub fn next(&self) -> Event {
        self.runtime
            .wait(Duration::from_mins(1))
            .expect("the app says something within a minute")
    }

    /// The window the app opened.
    pub fn window(&self) -> WindowId {
        loop {
            if let Event::Opened {
                window,
                width,
                height,
                ..
            } = self.next()
            {
                assert_eq!((width, height), (64.0, 32.0));
                return window;
            }
        }
    }

    /// Ticks until the next picture arrives.
    pub fn frame(&self) -> Frame {
        loop {
            match self.next() {
                Event::FrameWanted(_) => self.runtime.send(Request::Tick),
                Event::Frame { frame, .. } => return frame,
                _ => {}
            }
        }
    }

    pub fn input(&self, window: WindowId, inputs: impl IntoIterator<Item = Input>) {
        for input in inputs {
            self.runtime.send(Request::Input { window, input });
        }
    }

    /// Presses the left button in the window.
    pub fn click(&self, window: WindowId) {
        let press = Input::Button {
            button: Button::Left,
            pressed: true,
        };
        self.input(window, [Input::Motion { x: 10.0, y: 10.0 }, press]);
    }
}

pub fn pixel(frame: &Frame, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * frame.width + x) * 4) as usize;
    frame.rgba[at..at + 4].try_into().expect("four bytes")
}

pub fn key(text: &str) -> Input {
    Input::Key {
        key: text.to_owned(),
        text: Some(text.to_owned()),
        pressed: true,
        repeat: false,
    }
}
