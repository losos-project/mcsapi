//! What the surfaces changed on screen since the scene was last drawn.

use std::{
    collections::HashMap,
    hash::{BuildHasher, Hash, Hasher},
};

use smithay::{
    backend::renderer::{
        element::{Element, Id},
        utils::CommitCounter,
    },
    utils::{Buffer as BufferCoord, Physical, Rectangle, Scale},
};

use crate::pass::FrameHasher;

/// A surface as the scene last drew it: the commit it showed, where, and
/// where it said it was opaque, on which the wallpaper's clip depends.
pub struct Seen {
    commit: CommitCounter,
    geometry: Rectangle<i32, Physical>,
    /// The part of its buffer shown, which moves in a window cut to its
    /// bounds without the geometry changing.
    src: Rectangle<f64, BufferCoord>,
    opaque: u64,
}

/// Where `elements` changed on screen since `seen` was taken, and `seen`
/// brought up to date: the damage each surface reported since the commit
/// last drawn, all of a surface that is new, moved, resized or changed where
/// it is opaque, and where a surface no longer drawn was.
pub fn surface_damage<'a, S: BuildHasher + Default>(
    seen: &mut HashMap<Id, Seen, S>,
    elements: impl IntoIterator<Item = &'a dyn Element>,
    scale: Scale<f64>,
) -> Vec<Rectangle<i32, Physical>> {
    let mut damage = Vec::new();
    let mut now = HashMap::with_capacity_and_hasher(seen.len(), S::default());
    for element in elements {
        let geometry = element.geometry(scale);
        let opaque = {
            let mut hasher = FrameHasher::default();
            format!("{:?}", element.opaque_regions(scale)).hash(&mut hasher);
            hasher.finish()
        };
        match seen.remove(element.id()) {
            Some(before)
                if before.geometry == geometry
                    && before.src == element.src()
                    && before.opaque == opaque =>
            {
                damage.extend(
                    element
                        .damage_since(scale, Some(before.commit))
                        .iter()
                        .map(|d| Rectangle::new(d.loc + geometry.loc, d.size)),
                );
            }
            Some(before) => damage.extend([before.geometry, geometry]),
            None => damage.push(geometry),
        }
        now.insert(
            element.id().clone(),
            Seen {
                commit: element.current_commit(),
                geometry,
                src: element.src(),
                opaque,
            },
        );
    }
    damage.extend(seen.drain().map(|(_, gone)| gone.geometry));
    *seen = now;
    damage
}
