//! Telling where two frames differ.

use std::hash::{Hash as _, Hasher};

use mcsapi_canvas::{Clipped, Mesh, Rect};
use mcsapi_nearest::Nearest;
use smithay::utils::{Physical, Rectangle, Size};

use super::Pass;
use mcsapi_shell::{Blur, Placement};

/// A mesh's hash, and the pixels its corners cover.
#[derive(Clone, Copy, Debug)]
struct MeshPrint(u64, Option<Rectangle<i32, Physical>>);

impl MeshPrint {
    fn of(Clipped { clip, what }: &Clipped<Mesh>) -> Self {
        let mut hasher = FrameHasher::default();
        for v in [clip.min.x, clip.min.y, clip.max.x, clip.max.y] {
            hasher.write_u32(v.to_bits());
        }
        what.texture.hash(&mut hasher);
        hasher.write_u64(what.indices.len() as u64);
        for &i in &what.indices {
            hasher.write_u32(i);
        }
        for v in &what.vertices {
            for part in [v.pos.x, v.pos.y, v.uv.x, v.uv.y] {
                hasher.write_u32(part.to_bits());
            }
            hasher.write_u32(u32::from_le_bytes(v.color.to_array()));
        }
        Self(
            hasher.finish(),
            Self::pixels(what.bounds().intersect(*clip)),
        )
    }

    /// The pixels a box covers, rounded out, or none if it holds no pixel.
    fn pixels(rect: Rect) -> Option<Rectangle<i32, Physical>> {
        if !rect.is_positive() {
            return None;
        }
        let [x0, y0] = [rect.min.x, rect.min.y].map(|v| Nearest::<i32>::nearest(v.floor()));
        let [x1, y1] = [rect.max.x, rect.max.y].map(|v| Nearest::<i32>::nearest(v.ceil()));
        Some(Rectangle::new(
            (x0, y0).into(),
            ((x1 - x0).max(1), (y1 - y0).max(1)).into(),
        ))
    }
}

/// What a scene was drawn from that is built each frame: the screen's size,
/// the windows' placements and the blurs, as one hash, and each pass's
/// meshes, one hash and one box apiece, so a later frame can say where it
/// differs. It says nothing of pictures: a frame that changes one has none.
#[derive(Debug)]
pub struct Fingerprint {
    layout: u64,
    passes: Vec<Vec<MeshPrint>>,
}

impl Fingerprint {
    /// The fingerprint of a frame of `size`, `locked` or not.
    pub fn of<'a>(
        (size, locked): (Size<i32, Physical>, bool),
        placements: &[Placement],
        blurs: &[Blur],
        passes: impl IntoIterator<Item = &'a Pass>,
    ) -> Self {
        let mut hasher = FrameHasher::default();
        (size.w, size.h, locked).hash(&mut hasher);
        for p in placements {
            format!("{p:?}").hash(&mut hasher);
        }
        for b in blurs {
            format!("{b:?}").hash(&mut hasher);
        }
        let passes = passes.into_iter();
        Self {
            layout: hasher.finish(),
            passes: passes
                .map(|Pass(meshes)| meshes.iter().map(MeshPrint::of).collect())
                .collect(),
        }
    }

    /// Where the meshes differ from those of `before`, for a frame that
    /// differs from it in nothing else: `Some(None)` when nowhere,
    /// `Some(Some(area))` when only in `area` (the box round the meshes that
    /// went and the ones that came), and `None` when the whole scene may
    /// differ, as when a window moved.
    #[must_use]
    pub fn changed_since(&self, before: &Self) -> Option<Option<Rectangle<i32, Physical>>> {
        if self.layout != before.layout || self.passes.len() != before.passes.len() {
            return None;
        }
        // A pass's meshes are drawn in order, so what is the same at the
        // start and at the end of the list is the same on screen outside
        // the box round the ones between; the box is then drawn again with
        // everything in it, from the background up.
        let mut area: Option<Rectangle<i32, Physical>> = None;
        for (now, then) in self.passes.iter().zip(&before.passes) {
            let same_at_start = now.iter().zip(then).take_while(|(a, b)| a.0 == b.0).count();
            let same_at_end = now[same_at_start..]
                .iter()
                .rev()
                .zip(then[same_at_start..].iter().rev())
                .take_while(|(a, b)| a.0 == b.0)
                .count();
            for MeshPrint(_, bounds) in now[same_at_start..now.len() - same_at_end]
                .iter()
                .chain(&then[same_at_start..then.len() - same_at_end])
            {
                // A mesh that draws nothing has no box and changes nothing.
                if let Some(bounds) = bounds {
                    area = Some(area.map_or(*bounds, |a| a.merge(*bounds)));
                }
            }
        }
        Some(area)
    }
}

/// A fast hash for what every vertex of every frame goes through: `FxHash`'s
/// multiply and rotate, one word at a time. Only compared with the frame
/// before, so collisions are as rare as they need to be.
#[derive(Default)]
pub struct FrameHasher(u64);

impl Hasher for FrameHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u32(&mut self, i: u32) {
        self.write_u64(u64::from(i));
    }

    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}
