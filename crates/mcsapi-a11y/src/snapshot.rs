//! The merged tree as agents get it.

use std::collections::{HashMap, HashSet};

use accesskit::{Action, Node, NodeId, Rect, Role, Toggled, TreeUpdate};
use mcsapi::{Geometry, WindowId};
use mcsapi_nearest::Nearest;

use super::{Element, Merger, Origin, Snapshot, Source};

/// Flattens a merged tree for agents.
pub fn snapshot(merger: &Merger, update: &TreeUpdate) -> Snapshot {
    let by_id: HashMap<NodeId, &Node> = update.nodes.iter().map(|(id, n)| (*id, n)).collect();
    let Some(root) = update.tree.as_ref().map(|t| t.root) else {
        return Snapshot::default();
    };
    let mut snapshot = Snapshot::default();
    let mut index = HashMap::new();
    // (node, nearest kept ancestor, window)
    let mut stack = vec![(root, None::<u64>, None::<WindowId>)];
    let mut visited = HashSet::new();
    while let Some((id, parent, window)) = stack.pop() {
        if !visited.insert(id) {
            continue;
        }
        let Some(node) = by_id.get(&id) else {
            continue;
        };
        // Text runs repeat their label's text, word by word.
        if node.is_hidden() || node.role() == Role::TextRun {
            continue;
        }
        let source = merger.source(id);
        let window = match source {
            Some(Source::Window(w) | Source::Shell(w, ..)) => Some(w),
            _ => window,
        };
        let origin = match source {
            Some(Source::Root) | None => Origin::Desktop,
            Some(Source::Chrome(..)) => Origin::Chrome,
            Some(Source::Window(_)) => Origin::Window,
            Some(Source::Shell(_, _, origin)) => origin,
        };
        let name = node
            .label()
            .or_else(|| node.value().filter(|_| node.role() == Role::Label))
            .unwrap_or_default()
            .to_owned();
        let actions: Vec<Action> = ACTIONS
            .iter()
            .copied()
            .filter(|a| node.supports_action(*a))
            .collect();
        let structural = matches!(
            node.role(),
            Role::GenericContainer | Role::Unknown | Role::Group | Role::ScrollView
        );
        let keep = id == root || !(structural && name.is_empty() && actions.is_empty());
        let mut next_parent = parent;
        if keep {
            let element = Element {
                id: id.0,
                parent,
                role: node.role(),
                value: node.value().filter(|v| *v != name).map(str::to_owned),
                name,
                description: node.description().map(str::to_owned),
                bounds: node.bounds().map(whole_pixels),
                window,
                origin,
                focused: update.focus == id,
                disabled: node.is_disabled(),
                toggled: node.toggled().map(|t| t == Toggled::True),
                selected: node.is_selected(),
                expanded: node.is_expanded(),
                actions,
                children: Vec::new(),
            };
            if let Some(p) = parent.and_then(|p| index.get(&p).copied()) {
                let parent: &mut Element = &mut snapshot.elements[p];
                parent.children.push(id.0);
            }
            if element.focused {
                snapshot.focus = Some(id.0);
            }
            index.insert(id.0, snapshot.elements.len());
            snapshot.elements.push(element);
            next_parent = Some(id.0);
        }
        for child in node.children().iter().rev() {
            stack.push((*child, next_parent, window));
        }
    }
    snapshot
}

/// The box of a node, whose size is never negative.
fn whole_pixels(rect: Rect) -> Geometry {
    let origin: (i32, i32) = (rect.x0.round().nearest(), rect.y0.round().nearest());
    let size: (i32, i32) = (
        rect.width().round().max(0.0).nearest(),
        rect.height().round().max(0.0).nearest(),
    );
    Geometry::new(origin.into(), size.into())
}

/// Actions worth telling agents about.
const ACTIONS: [Action; 10] = [
    Action::Click,
    Action::Focus,
    Action::SetValue,
    Action::Increment,
    Action::Decrement,
    Action::Expand,
    Action::Collapse,
    Action::ScrollIntoView,
    Action::ScrollUp,
    Action::ScrollDown,
];
