//! One layer of a frame, as triangles.

use mcsapi::Geometry;
use mcsapi_canvas::{Clipped, Drawn, Mesh, Pos2, Rect, Vec2};
use smithay::utils::{Physical, Rectangle};

use crate::Motion;

mod fingerprint;
#[cfg(test)]
mod tests;

pub(super) use fingerprint::{Fingerprint, FrameHasher};

/// The meshes of one layer, bottom to top.
#[derive(Debug, Default)]
pub(super) struct Pass(pub(super) Vec<Clipped<Mesh>>);

impl From<Drawn> for Pass {
    fn from(drawn: Drawn) -> Self {
        Self(drawn.meshes())
    }
}

impl Pass {
    /// Moves what was drawn at `window`'s frame to where `m` draws it, and
    /// fades it by `m`'s opacity: every corner and clip is mapped, so the
    /// shapes are stretched rather than laid out again.
    pub(super) fn follow(&mut self, window: Geometry, m: Motion) {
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

    /// Keeps it to `areas`: each mesh is drawn once for every area it
    /// overlaps, scissored to it, and not at all outside them.
    pub(super) fn keep(&mut self, areas: &[Rectangle<i32, Physical>]) {
        let areas: Vec<Rect> = areas
            .iter()
            .map(|a| {
                Rect::from_min_size(
                    Pos2::new(a.loc.x as f32, a.loc.y as f32),
                    Vec2::new(a.size.w as f32, a.size.h as f32),
                )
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
