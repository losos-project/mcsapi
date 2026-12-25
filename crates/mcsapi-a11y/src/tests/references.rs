//! What nodes hold and point to, across the trees they came from.

use accesskit::{Action, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use mcsapi::WindowId;

use super::{
    super::{
        Origin, Subtree,
        merger::{Merger, Source},
        snapshot,
    },
    canvas, chrome_like, window,
};

#[test]
fn shell_subtrees_hang_under_their_window() {
    let mut close = Node::new(Role::Button);
    close.set_label("Close");
    close.add_action(Action::Click);
    let w = WindowId::new(3).unwrap();
    let subtree = Subtree {
        window: w,
        roots: vec![NodeId(1)],
        nodes: vec![(NodeId(1), close)],
        origin: Origin::Shell,
    };
    let mut merger = Merger::new("desktop");
    let update = merger.build(&[], &[window(3, "Term", true)], &[subtree]);
    let snap = snapshot(&merger, &update);
    let close = snap.elements.iter().find(|e| e.name == "Close").unwrap();
    assert_eq!(close.origin, Origin::Shell);
    assert_eq!(close.window, Some(w));
    assert_eq!(
        merger.source(NodeId(close.id)),
        Some(Source::Shell(w, NodeId(1), Origin::Shell))
    );
    let term = snap.get(close.parent.unwrap()).unwrap();
    assert_eq!(term.name, "Term");
    assert!(term.focused);
}

#[test]
fn text_selections_follow_their_runs_or_go() {
    let mut field = Node::new(Role::TextInput);
    field.set_children(vec![NodeId(3)]);
    let at = |node| accesskit::TextPosition {
        node: NodeId(node),
        character_index: 1,
    };
    field.set_text_selection(accesskit::TextSelection {
        anchor: at(3),
        focus: at(3),
    });
    let mut broken = Node::new(Role::TextInput);
    broken.set_text_selection(accesskit::TextSelection {
        anchor: at(99),
        focus: at(99),
    });
    let mut root = Node::new(Role::GenericContainer);
    root.set_children(vec![NodeId(2), NodeId(4)]);
    let update = TreeUpdate {
        nodes: vec![
            (NodeId(1), root),
            (NodeId(2), field),
            (NodeId(3), Node::new(Role::TextRun)),
            (NodeId(4), broken),
        ],
        tree: Some(TreeInfo::new(NodeId(1))),
        tree_id: TreeId::ROOT,
        focus: NodeId(1),
    };
    let mut merger = Merger::new("desktop");
    let merged = merger.build(&canvas(&update), &[], &[]);
    let id = |src| *merger.ids.get(&Source::Chrome(None, NodeId(src))).unwrap();
    let node = |n| &merged.nodes.iter().find(|(i, _)| *i == id(n)).unwrap().1;
    let selection = node(2).text_selection().unwrap();
    assert_eq!(selection.anchor.node, id(3));
    assert_eq!(selection.focus.character_index, 1);
    assert!(
        node(4).text_selection().is_none(),
        "dangling selection dropped"
    );
}

#[test]
fn vanished_nodes_are_forgotten_and_cycles_do_not_hang() {
    let looped = chrome_like(
        1,
        &[
            (1, Role::GenericContainer, "", &[2]),
            (2, Role::Button, "A", &[1, 2]),
        ],
        1,
    );
    let mut merger = Merger::new("desktop");
    let update = merger.build(&canvas(&looped), &[], &[]);
    assert_eq!(snapshot(&merger, &update).elements.len(), 2);
    let empty = chrome_like(1, &[(1, Role::GenericContainer, "", &[])], 1);
    merger.build(&canvas(&empty), &[], &[]);
    assert_eq!(merger.ids.len(), 1, "only the root is left");
}
