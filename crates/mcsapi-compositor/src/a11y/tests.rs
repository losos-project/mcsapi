//! What the merged tree holds, and in which order.

use std::borrow::Cow;

use accesskit::{Action, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use mcsapi::{Geometry, WindowId};

use super::{
    Origin,
    merger::{Chrome, Merger, Source, WindowInfo},
    snapshot,
};

mod references;

pub(super) fn chrome_like(
    root: u64,
    nodes: &[(u64, Role, &str, &[u64])],
    focus: u64,
) -> TreeUpdate {
    TreeUpdate {
        nodes: nodes
            .iter()
            .map(|(id, role, label, children)| {
                let mut n = Node::new(*role);
                if !label.is_empty() {
                    n.set_label(*label);
                }
                if *role == Role::Button {
                    n.add_action(Action::Click);
                    n.add_action(Action::Focus);
                }
                n.set_children(children.iter().map(|c| NodeId(*c)).collect::<Vec<_>>());
                (NodeId(*id), n)
            })
            .collect(),
        tree: Some(TreeInfo::new(NodeId(root))),
        tree_id: TreeId::ROOT,
        focus: NodeId(focus),
    }
}

pub(super) fn canvas(tree: &TreeUpdate) -> [Chrome<'_>; 1] {
    [(None, Cow::Borrowed(tree))]
}

pub(super) fn window(n: u64, title: &'static str, focused: bool) -> WindowInfo<'static> {
    WindowInfo {
        window: WindowId::new(n).unwrap(),
        title,
        app_id: "org.example.app",
        frame: Geometry::new((10, 20).into(), (300, 200).into()),
        focused,
    }
}

#[test]
fn chrome_widgets_get_stable_ids_and_the_focus() {
    let chrome = chrome_like(
        1,
        &[
            (1, Role::GenericContainer, "", &[7]),
            (7, Role::Button, "Overview", &[]),
        ],
        7,
    );
    let mut merger = Merger::new("desktop");
    let windows = [window(1, "Editor", true)];
    let first = merger.build(&canvas(&chrome), &windows, &[]);
    let snap = snapshot(&merger, &first);
    let names: Vec<&str> = snap.elements.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["desktop", "Overview", "Editor"]);
    let overview = &snap.elements[1];
    assert_eq!(overview.origin, Origin::Chrome);
    assert_eq!(snap.focus, Some(overview.id), "the focused chrome widget");

    let rebuilt = merger.build(&canvas(&chrome), &windows, &[]);
    let again = snapshot(&merger, &rebuilt);
    assert_eq!(again.get(overview.id).unwrap().name, "Overview");
    assert_eq!(
        merger.source(NodeId(overview.id)),
        Some(Source::Chrome(None, NodeId(7)))
    );
}

#[test]
fn two_trees_of_the_chrome_may_use_the_same_ids() {
    let tree = |name| {
        chrome_like(
            1,
            &[(1, Role::Window, "", &[7]), (7, Role::Button, name, &[])],
            7,
        )
    };
    let (dialog, bar) = (tree("Allow"), tree("Overview"));
    let chrome = [
        (Some(4), Cow::Borrowed(&dialog)),
        (None, Cow::Borrowed(&bar)),
    ];
    let mut merger = Merger::new("desktop");
    let update = merger.build(&chrome, &[], &[]);
    let snap = snapshot(&merger, &update);
    let names: Vec<&str> = snap.elements.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["desktop", "Allow", "Overview"]);
    let allow = &snap.elements[1];
    assert_eq!(snap.focus, Some(allow.id), "the first one's focus counts");
    let source = merger.source(NodeId(allow.id));
    assert_eq!(source, Some(Source::Chrome(Some(4), NodeId(7))));
}

#[test]
fn unnamed_containers_are_flattened_and_windows_listed_topmost_first() {
    let chrome = chrome_like(1, &[(1, Role::GenericContainer, "", &[])], 1);
    let mut merger = Merger::new("desktop");
    let windows = [window(1, "Bottom", false), window(2, "Top", false)];
    let update = merger.build(&canvas(&chrome), &windows, &[]);
    let snap = snapshot(&merger, &update);
    let names: Vec<&str> = snap.elements.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["desktop", "Top", "Bottom"]);
    assert_eq!(
        snap.focus,
        Some(snap.elements[0].id),
        "nothing focused: the root"
    );
    assert_eq!(snap.elements[1].parent, Some(snap.elements[0].id));
}
