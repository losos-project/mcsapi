//! A run of meshes that can be drawn by itself.

use std::ops::Range;

use mcsapi_canvas::{Clipped, Color32, Mesh, Pos2, Rect, TextureId, Vertex};
use mcsapi_nearest::Nearest;
use smithay::utils::{Physical, Rectangle};

use crate::pass::Pass;

/// Meshes of a pass that lie on one another, and where they draw.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Part {
    meshes: Range<usize>,
    area: Rectangle<i32, Physical>,
    /// Where they still draw by themselves, if only a part is taken.
    rest: Option<Rect>,
}

impl Part {
    /// A strip is this many rows high, or several times that, so that it
    /// seldom has another size than the frame before.
    fn strip() -> i32 {
        32
    }

    /// The longest runs of `pass` of which `can_draw` says that they can be
    /// drawn, as far as they are within `clip`.
    pub(super) fn of(
        pass: &Pass,
        clip: Rectangle<i32, Physical>,
        can_draw: impl Fn(&Mesh) -> bool,
    ) -> Vec<Self> {
        let mut parts: Vec<Self> = Vec::new();
        for (at, Clipped { clip: cut, what }) in pass.0.iter().enumerate() {
            if !can_draw(what) {
                continue;
            }
            let area = Pass::pixels(what.bounds().intersect(*cut));
            let Some(area) = area.and_then(|area| area.intersection(clip)) else {
                continue;
            };
            match parts.last_mut() {
                // Those between the two draw nothing here, or are another's.
                Some(last)
                    if pass.0[last.meshes.end..at]
                        .iter()
                        .all(|m| can_draw(&m.what)) =>
                {
                    last.meshes.end = at + 1;
                    last.area = last.area.merge(area);
                }
                _ => parts.push(Self {
                    meshes: at..at + 1,
                    area,
                    rest: None,
                }),
            }
        }
        parts
    }

    /// As much of it from the top as `pixels` are enough for, if any.
    pub(super) fn first(mut self, pixels: u64) -> Option<Self> {
        if pixels >= self.pixels() {
            return Some(self);
        }
        let Rectangle { loc, size } = self.area;
        let rows: i32 = (pixels / u64::from(self.size()[0].max(1))).nearest();
        let rows = rows - rows % Self::strip();
        self.area.size.h = rows;
        self.rest = Some(Self::rect(Rectangle::new(
            (loc.x, loc.y + rows).into(),
            (size.w, size.h - rows).into(),
        )));
        (rows > 0).then_some(self)
    }

    fn rect(Rectangle { loc, size }: Rectangle<i32, Physical>) -> Rect {
        let [left, top, right, bottom]: [f32; 4] =
            [loc.x, loc.y, loc.x + size.w, loc.y + size.h].map(Nearest::nearest);
        Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom))
    }

    /// How many pixels it covers.
    pub(super) fn pixels(&self) -> u64 {
        let [w, h] = self.size();
        u64::from(w) * u64::from(h)
    }

    /// Its width and height.
    pub(super) fn size(&self) -> [u32; 2] {
        [self.area.size.w, self.area.size.h].map(Nearest::nearest)
    }

    /// Where it is on a screen of `height`, counted from the bottom.
    pub(super) fn upwards(&self, height: i32) -> Rectangle<i32, Physical> {
        let Rectangle { loc, size } = self.area;
        Rectangle::new((loc.x, height - loc.y - size.h).into(), size)
    }

    /// Takes the meshes out of `pass`, and leaves `picture` in their place,
    /// whose rows run from the bottom as GL reads them. What is not taken of
    /// them stays.
    pub(super) fn replace(&self, pass: &mut Pass, picture: TextureId) -> Pass {
        let clip = Self::rect(self.area);
        let corners = [clip.min, clip.right_top(), clip.left_bottom(), clip.max];
        let shown = [(0.0, 1.0), (1.0, 1.0), (0.0, 0.0), (1.0, 0.0)];
        let vertices = corners.into_iter().zip(shown).map(|(pos, (u, v))| Vertex {
            pos,
            uv: Pos2::new(u, v),
            color: Color32::WHITE,
        });
        let what = Mesh {
            texture: Some(picture),
            vertices: vertices.collect(),
            indices: vec![0, 1, 2, 1, 2, 3],
        };
        let meshes = &pass.0[self.meshes.clone()];
        let rest = self.rest.iter().flat_map(|rest| {
            meshes.iter().map(|mesh| Clipped {
                clip: mesh.clip.intersect(*rest),
                what: mesh.what.clone(),
            })
        });
        let left_there: Vec<_> = std::iter::once(Clipped { clip, what })
            .chain(rest)
            .collect();
        Pass(pass.0.splice(self.meshes.clone(), left_there).collect())
    }
}
