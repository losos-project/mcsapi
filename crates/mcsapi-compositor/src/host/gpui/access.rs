//! What a screen reader is told of the GPUI app's windows: what is in each,
//! where the chrome painted it.

use std::{borrow::Cow, collections::HashMap};

use accesskit::{NodeId, TreeId, TreeInfo, TreeUpdate};
use mcsapi_canvas::{Clipped, Pos2, Rect, Shape, TextureId, Vec2};
use mcsapi_nearest::Nearest;
use smithay_gpui::{WindowId, gpui::accesskit as theirs};

use super::{Layer, place::Place, told::Told};
use mcsapi_a11y::Chrome;

impl Layer {
    /// Notes where the chrome painted the pictures.
    pub(in crate::host) fn find(&mut self, shapes: &[Clipped<Shape>]) {
        let Self {
            windows, access, ..
        } = self;
        access.find(shapes, |texture| {
            let ours = windows.iter().find(|(_, picture)| picture.id == texture);
            ours.map(|(window, _)| *window)
        });
    }

    /// What is in the windows the chrome painted, topmost first.
    pub(in crate::host) fn views(&self) -> Vec<Chrome<'static>> {
        self.access.views()
    }

    /// Where to press an element of the window with this number.
    pub(in crate::host) fn point(&self, window: u64, node: NodeId) -> Option<Pos2> {
        self.access.point(WindowId(window), node)
    }
}

/// What the app said of its windows, and where they are.
#[derive(Debug, Default)]
pub(super) struct Access {
    trees: HashMap<WindowId, theirs::TreeUpdate>,
    /// The size of each picture, in its own pixels.
    sizes: HashMap<WindowId, Vec2>,
    /// Bottom to top.
    places: Vec<Place>,
}

impl Access {
    /// Keeps what is in a window.
    pub(super) fn tell(&mut self, window: WindowId, tree: theirs::TreeUpdate) {
        self.trees.insert(window, tree);
    }

    /// Keeps the size of its picture.
    pub(super) fn sized(&mut self, window: WindowId, pixels: [u32; 2]) {
        let [width, height] = pixels.map(Nearest::nearest);
        self.sizes.insert(window, Vec2::new(width, height));
    }

    /// Forgets a closed window.
    pub(super) fn forget(&mut self, window: WindowId) {
        self.trees.remove(&window);
        self.sizes.remove(&window);
    }

    /// Finds the pictures among what the chrome painted. `window` says whose
    /// a texture is.
    pub(super) fn find(
        &mut self,
        shapes: &[Clipped<Shape>],
        window: impl Fn(TextureId) -> Option<WindowId>,
    ) {
        let places = shapes.iter().filter_map(|Clipped { clip, what }| {
            let Shape::Rect(shape) = what else {
                return None;
            };
            let (texture, uv) = shape.picture.filter(|_| shape.fill.a() > 0)?;
            Some(Place {
                window: window(texture)?,
                rect: shape.rect,
                uv,
                seen: shape.rect.intersect(*clip),
            })
        });
        self.places = places.collect();
    }

    /// The trees of the windows that are seen, topmost first.
    pub(super) fn views(&self) -> Vec<Chrome<'static>> {
        let mut windows: Vec<WindowId> = Vec::new();
        for place in self.places.iter().rev() {
            if !windows.contains(&place.window) {
                windows.push(place.window);
            }
        }
        let tree = |window| Some((Some(window), self.tree(WindowId(window))?));
        let trees = windows.into_iter().filter_map(|window| tree(window.0));
        trees.map(|(id, tree)| (id, Cow::Owned(tree))).collect()
    }

    /// Where to press the element `node` of `window`, if it can be seen and
    /// no other window is over it.
    pub(super) fn point(&self, window: WindowId, node: NodeId) -> Option<Pos2> {
        let (.., part) = self
            .parts(window)?
            .into_iter()
            .find(|(id, ..)| *id == node)?;
        let ours = self.places.iter().rev().filter(|p| p.window == window);
        let points = ours.filter_map(|place| Some(place.show(part?)?.center()));
        points.into_iter().find(|at| {
            let over = self.places.iter().rev().find(|p| p.seen.contains(*at));
            over.is_some_and(|place| place.window == window)
        })
    }

    /// Every element of `window` and the box it is in, from 0 to 1 as in
    /// [`Place::uv`], unless the list it is in is scrolled past it.
    fn parts(&self, window: WindowId) -> Option<Vec<(NodeId, &theirs::Node, Option<Rect>)>> {
        let (update, size) = (self.trees.get(&window)?, *self.sizes.get(&window)?);
        let nodes: HashMap<_, _> = update.nodes.iter().map(|(id, node)| (*id, node)).collect();
        let mut left = vec![(update.tree.as_ref()?.root, Rect::WHOLE)];
        let mut parts = Vec::with_capacity(nodes.len());
        while let Some((id, clip)) = left.pop() {
            let Some(node) = nodes.get(&id) else {
                continue;
            };
            let part = node.bounds().map_or(clip, |b| {
                let [x0, y0, x1, y1] = [b.x0, b.y0, b.x1, b.y1].map(Nearest::<f32>::nearest);
                let at = |x, y| Pos2::new(x / size.x, y / size.y);
                Rect::from_min_max(at(x0, y0), at(x1, y1)).intersect(clip)
            });
            let clip = match node.role() {
                theirs::Role::List | theirs::Role::ListBox | theirs::Role::ScrollView => part,
                _ => clip,
            };
            left.extend(node.children().iter().map(|child| (*child, clip)));
            parts.push((NodeId(id.0), *node, part.is_positive().then_some(part)));
        }
        Some(parts)
    }

    fn tree(&self, window: WindowId) -> Option<TreeUpdate> {
        let update = self.trees.get(&window)?;
        let places = || self.places.iter().filter(|place| place.window == window);
        let nodes = self.parts(window)?.into_iter().map(|(id, node, part)| {
            let shown = places().filter_map(|place| place.show(part?));
            (id, Told(node).node(shown.reduce(|a, b| a.union(b))))
        });
        Some(TreeUpdate {
            nodes: nodes.collect(),
            tree: Some(TreeInfo::new(NodeId(update.tree.as_ref()?.root.0))),
            tree_id: TreeId::ROOT,
            focus: NodeId(update.focus.0),
        })
    }
}

#[cfg(test)]
mod tests;
