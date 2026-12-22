//! Pictures on the graphics card.

use std::sync::{
    Arc, Mutex, PoisonError,
    atomic::{AtomicU64, Ordering},
};

/// Names a picture on the graphics card, on every canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureId(u64);

impl TextureId {
    /// A name no other picture has.
    #[must_use]
    pub fn unique() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// How a picture is drawn larger or smaller than it is, always smoothly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    /// Its edge goes on past it.
    #[default]
    Smooth,
    /// It starts over past its edge.
    Tiled,
}

/// A picture's pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    size: [usize; 2],
    rgba: Vec<u8>,
}

impl Image {
    /// A picture from its rows, top to bottom, four bytes to a pixel: red,
    /// green and blue multiplied by the alpha, then the alpha. `None` if
    /// there are not as many as `size` says.
    #[must_use]
    pub fn new(size: [usize; 2], rgba: Vec<u8>) -> Option<Self> {
        (rgba.len() == size[0] * size[1] * 4).then_some(Self { size, rgba })
    }

    /// The same from pixels that are not multiplied by their alpha.
    #[must_use]
    pub fn from_unmultiplied(size: [usize; 2], mut rgba: Vec<u8>) -> Option<Self> {
        let (pixels, _) = rgba.as_chunks_mut::<4>();
        for pixel in pixels.iter_mut().filter(|pixel| pixel[3] < 255) {
            let [r, g, b, a] = *pixel;
            *pixel = crate::Color32::from_rgba_unmultiplied(r, g, b, a).to_array();
        }
        Self::new(size, rgba)
    }

    /// How wide and high it is.
    #[must_use]
    pub fn size(&self) -> [usize; 2] {
        self.size
    }

    /// Its pixels.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }
}

/// What the graphics card is to do before a frame is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum TextureChange {
    /// Keep a picture, instead of the one that had its name.
    Set {
        /// Its name.
        id: TextureId,
        /// The picture.
        image: Image,
        /// How it is drawn.
        filter: Filter,
    },
    /// Forget one.
    Free(TextureId),
}

/// The changes no frame has taken yet.
#[derive(Clone, Debug, Default)]
pub(crate) struct Changes(Arc<Mutex<Vec<TextureChange>>>);

impl Changes {
    fn push(&self, change: TextureChange) {
        let mut changes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        changes.push(change);
    }

    pub(crate) fn take(&self) -> Vec<TextureChange> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// A picture on the graphics card, until this is dropped.
#[derive(Debug)]
pub struct TextureHandle {
    id: TextureId,
    size: [usize; 2],
    filter: Filter,
    changes: Changes,
}

impl TextureHandle {
    pub(crate) fn new(changes: Changes, image: Image, filter: Filter) -> Self {
        let mut texture = Self {
            id: TextureId::unique(),
            size: image.size,
            filter,
            changes,
        };
        texture.set(image);
        texture
    }

    /// Its name, to paint it by.
    #[must_use]
    pub fn id(&self) -> TextureId {
        self.id
    }

    /// How many pixels wide and high it is.
    #[must_use]
    pub fn size(&self) -> [usize; 2] {
        self.size
    }

    /// Shows another picture.
    pub fn set(&mut self, image: Image) {
        self.size = image.size;
        self.changes.push(TextureChange::Set {
            id: self.id,
            image,
            filter: self.filter,
        });
    }
}

impl Drop for TextureHandle {
    fn drop(&mut self) {
        self.changes.push(TextureChange::Free(self.id));
    }
}
