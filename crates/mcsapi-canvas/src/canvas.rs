//! The canvas itself.

use std::{
    any::Any,
    fmt,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use accesskit::Role;
use mcsapi_nearest::Nearest;

use crate::{
    Clipped, Drawn, Event, Filter, Frame, Id, Image, Input, Order, Painter, Pos2, Rect, Shape,
    TextureHandle, Touch, access::Names, memory::Memory, sense::Senses, texture::Changes,
};

type Again = Box<dyn Fn(Duration) + Send + Sync>;

#[derive(Default)]
struct State {
    frame: Arc<Frame>,
    layers: Vec<(Order, Clipped<Shape>)>,
    senses: Senses,
    memory: Memory,
    names: Names,
    /// Whether the last frame asked for this one at once.
    moving: bool,
}

/// What the chrome is painted on, frame after frame. Clones are the same
/// canvas, on any thread.
#[derive(Clone, Default)]
pub struct Canvas {
    state: Arc<Mutex<State>>,
    changes: Changes,
    again: Option<Arc<Again>>,
}

impl Canvas {
    /// The length of a frame when there was none just before it.
    const STEP: f32 = 1.0 / 60.0;

    /// A canvas that calls `again` when it wants another frame, after so
    /// long.
    #[must_use]
    pub fn new(again: impl Fn(Duration) + Send + Sync + 'static) -> Self {
        Self {
            again: Some(Arc::new(Box::new(again))),
            ..Self::default()
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Paints one frame. Several at the same time are one, in parts.
    pub fn run(&self, input: Input, paint: impl FnOnce(&Self)) -> Drawn {
        self.start(input);
        paint(self);
        let mut state = self.state();
        let mut layers = std::mem::take(&mut state.layers);
        layers.sort_by_key(|(order, _)| *order);
        Drawn {
            shapes: layers.into_iter().map(|(_, shape)| shape).collect(),
            textures: self.changes.take(),
            access: state.names.take(),
        }
    }

    fn start(&self, input: Input) {
        let mut state = self.state();
        let before = state.frame.clone();
        let (mut pointer, mut moved) = (before.pointer, before.moved);
        for event in &input.events {
            let now = match event {
                Event::Moved(at) | Event::Button { at, .. } => Some(*at),
                Event::Left => None,
                _ => continue,
            };
            if now != pointer {
                (pointer, moved) = (now, input.time);
            }
        }
        let step = if input.time <= before.input.time {
            // More of the same frame.
            before.step
        } else if std::mem::take(&mut state.moving) {
            (input.time - before.input.time).nearest()
        } else {
            Self::STEP
        };
        state.senses.start(&input.events, pointer);
        state.frame = Arc::new(Frame {
            input,
            number: before.number + 1,
            step,
            pointer,
            moved,
        });
    }

    /// The frame being painted.
    #[must_use]
    pub fn frame(&self) -> Arc<Frame> {
        self.state().frame.clone()
    }

    /// The screen.
    #[must_use]
    pub fn screen(&self) -> Rect {
        self.state().frame.input.screen
    }

    /// Physical pixels to a logical one.
    #[must_use]
    pub fn scale(&self) -> f32 {
        self.state().frame.input.scale
    }

    /// What paints in the layer `order`, anywhere on the screen.
    #[must_use]
    pub fn painter(&self, order: Order) -> Painter {
        Painter::new(self.clone(), order, self.screen())
    }

    pub(crate) fn paint(&self, order: Order, shape: Clipped<Shape>) {
        self.state().layers.push((order, shape));
    }

    /// What the pointer does to `rect` in the layer `order`. It also keeps
    /// the pointer from what is under it.
    #[must_use]
    pub fn sense(&self, id: Id, order: Order, rect: Rect) -> Touch {
        self.state().senses.sense(id, order, rect)
    }

    /// Whether the pointer at `at` is something's that floats over the
    /// chrome, or was pressed on anything.
    #[must_use]
    pub fn wants_pointer(&self, at: Pos2) -> bool {
        self.state().senses.wants_pointer(at)
    }

    /// Tells screen readers and agents what is at `rect`. They can click a
    /// button, which [`Canvas::sense`] with the same `id` then says.
    pub fn name(&self, id: Id, rect: Rect, role: Role, label: &str) {
        self.state().names.add(id, rect, role, label);
    }

    /// What was last kept under `id`.
    #[must_use]
    pub fn recall<T: Any + Clone>(&self, id: Id) -> Option<T> {
        self.state().memory.get(id)
    }

    /// Keeps `value` under `id`.
    pub fn keep<T: Any + Send>(&self, id: Id, value: T) {
        self.state().memory.set(id, value);
    }

    /// Asks for another frame at once.
    pub fn request_repaint(&self) {
        self.request_repaint_after(Duration::ZERO);
    }

    /// Asks for another frame after a while.
    pub fn request_repaint_after(&self, wait: Duration) {
        if wait.is_zero() {
            self.state().moving = true;
        }
        if let Some(again) = &self.again {
            again(wait);
        }
    }

    /// Brings a picture to the graphics card.
    #[must_use]
    pub fn load_texture(&self, image: Image, filter: Filter) -> TextureHandle {
        TextureHandle::new(self.changes.clone(), image, filter)
    }
}

impl fmt::Debug for Canvas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Canvas").finish_non_exhaustive()
    }
}
