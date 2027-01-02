//! One layer of a frame, as triangles.

use mcsapi::Geometry;
use mcsapi_canvas::{Clipped, Drawn, Mesh, Pos2, Rect, Vec2};
use mcsapi_nearest::Nearest;
use smithay::utils::{Physical, Rectangle};

use mcsapi_shell::Motion;

mod fingerprint;
#[cfg(test)]
mod tests;

pub use fingerprint::{Fingerprint, FrameHasher};

/// The meshes of one layer, bottom to top.
#[derive(Debug, Default)]
pub struct Pass(pub Vec<Clipped<Mesh>>);

impl From<Drawn> for Pass {
    fn from(drawn: Drawn) -> Self {
        Self(drawn.meshes())
    }
}

impl Pass {
    /// Moves what was drawn at `window`'s frame to where `m` draws it, and
    /// fades it by `m`'s opacity: every corner and clip is mapped, so the
    /// shapes are stretched rather than laid out again.
    pub fn follow(&mut self, window: Geometry, m: Motion) {
        let map = |p: Pos2| {
            let (x, y) = m.map(window, (p.x, p.y));
            Pos2::new(x, y)
        };
        let fade = f32::from(m.opacity) / 255.0;
        for Clipped { clip, what } in &mut self.0 {
            *clip = Rect::from_min_max(map(clip.min), map(clip.max));
            for v in &mut what.vertices {
                v.pos = map(v.pos);
                v.color = v.color.gamma_multiply(fade);
            }
        }
    }

    /// The pixels a box covers, rounded out, or none if it holds no pixel.
    pub(crate) fn pixels(rect: Rect) -> Option<Rectangle<i32, Physical>> {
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

    /// Keeps it to `areas`: each mesh is drawn once for every area it
    /// overlaps, scissored to it, and not at all outside them.
    pub fn keep(&mut self, areas: &[Rectangle<i32, Physical>]) {
        let areas: Vec<Rect> = areas
            .iter()
            .map(|a| {
                let [x, y, w, h] = [a.loc.x, a.loc.y, a.size.w, a.size.h].map(Nearest::nearest);
                Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
            })
            .collect();
        let whole = std::mem::take(&mut self.0).into_iter();
        self.0 = whole
            .flat_map(|Clipped { clip, what }| {
                let clips = areas.iter().map(move |area| clip.intersect(*area));
                clips
                    .filter(Rect::is_positive)
                    .map(move |clip| Clipped {
                        clip,
                        what: what.clone(),
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
    }
}
