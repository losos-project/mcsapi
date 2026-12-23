use accesskit::{Action, Node, NodeId, Role};
use mcsapi_canvas::{Canvas, Color32, Input, Order, Painter, Pos2, Rect, TextureId, Vec2};
use smithay_gpui::{WindowId, gpui::accesskit as theirs};

use super::Access;

/// A list of two buttons, 20 pixels high each, that shows 30 of them.
fn list() -> theirs::TreeUpdate {
    let node = |role, label: &str, y: (f64, f64), children: &[u64]| {
        let mut node = theirs::Node::new(role);
        node.set_label(label);
        node.set_bounds(theirs::Rect::new(0.0, y.0, 100.0, y.1));
        node.set_children(
            children
                .iter()
                .map(|id| theirs::NodeId(*id))
                .collect::<Vec<_>>(),
        );
        node.add_action(theirs::Action::Click);
        node
    };
    let (button, list) = (theirs::Role::Button, theirs::Role::ListBox);
    let nodes = [
        (0, node(theirs::Role::Window, "", (0.0, 40.0), &[1])),
        (1, node(list, "Apps", (0.0, 30.0), &[2, 3])),
        (2, node(button, "Files", (0.0, 20.0), &[])),
        (3, node(button, "Danube", (30.0, 50.0), &[])),
    ];
    theirs::TreeUpdate {
        nodes: nodes
            .into_iter()
            .map(|(id, node)| (theirs::NodeId(id), node))
            .collect(),
        tree: Some(theirs::Tree::new(theirs::NodeId(0))),
        tree_id: theirs::TreeId::ROOT,
        focus: theirs::NodeId(2),
    }
}

fn boxed(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, height))
}

const LIST: WindowId = WindowId(7);
const OTHER: WindowId = WindowId(8);

/// The list in a window of 100 by 40 pixels, and what `paint` painted of it
/// and of another window, whose pictures are the two textures.
fn painted(paint: impl Fn(&Painter, [TextureId; 2])) -> Access {
    let ids = [TextureId::unique(), TextureId::unique()];
    let mut access = Access::default();
    access.tell(LIST, list());
    access.sized(LIST, [100, 40]);
    let input = Input {
        screen: boxed(0.0, 0.0, 800.0, 600.0),
        ..Input::default()
    };
    let drawn = Canvas::default().run(input, |canvas| paint(&canvas.painter(Order::Middle), ids));
    access.find(&drawn.shapes, |id| match id {
        id if id == ids[0] => Some(LIST),
        id if id == ids[1] => Some(OTHER),
        _ => None,
    });
    access
}

fn named(access: &Access, name: &str) -> Option<Node> {
    let views = access.views();
    let mut nodes = views.iter().flat_map(|(_, tree)| &tree.nodes);
    nodes
        .find(|(_, node)| node.label() == Some(name))
        .map(|(_, node)| node.clone())
}

#[test]
fn an_element_is_where_its_picture_was_painted() {
    // Twice as large as it was drawn, as on a screen at half the scale.
    let access = painted(|painter, [list, _]| {
        painter.image(
            list,
            boxed(10.0, 20.0, 200.0, 80.0),
            Rect::WHOLE,
            Color32::WHITE,
        );
    });
    let files = named(&access, "Files").expect("it is painted");
    assert_eq!(files.role(), Role::Button);
    assert_eq!(
        files.bounds(),
        Some(accesskit::Rect::new(10.0, 20.0, 210.0, 60.0))
    );
    assert!(files.supports_action(Action::Click));
    assert_eq!(access.point(LIST, NodeId(2)), Some(Pos2::new(110.0, 40.0)));
    let [(layer, tree)] = &access.views()[..] else {
        panic!("one window is painted");
    };
    assert_eq!((*layer, tree.focus), (Some(7), NodeId(2)));
}

#[test]
fn what_is_not_painted_is_not_there() {
    let access = painted(|_, _| {});
    assert!(access.views().is_empty());
    assert_eq!(access.point(LIST, NodeId(2)), None);
}

#[test]
fn what_a_list_scrolled_past_is_read_but_not_pressed() {
    let access = painted(|painter, [list, _]| {
        painter.image(
            list,
            boxed(0.0, 0.0, 100.0, 40.0),
            Rect::WHOLE,
            Color32::WHITE,
        );
    });
    let danube = named(&access, "Danube").expect("it is in the list");
    assert_eq!(danube.bounds(), None);
    assert!(!danube.supports_action(Action::Click));
    assert_eq!(access.point(LIST, NodeId(3)), None);
}

#[test]
fn a_part_painted_elsewhere_takes_its_elements_along() {
    let access = painted(|painter, [list, _]| {
        let top = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 0.5));
        painter.image(list, boxed(300.0, 100.0, 100.0, 20.0), top, Color32::WHITE);
    });
    assert_eq!(access.point(LIST, NodeId(2)), Some(Pos2::new(350.0, 110.0)));
}

#[test]
fn what_another_window_covers_is_not_pressed() {
    let access = painted(|painter, [list, other]| {
        painter.image(
            list,
            boxed(0.0, 0.0, 100.0, 40.0),
            Rect::WHOLE,
            Color32::WHITE,
        );
        painter.image(
            other,
            boxed(40.0, 0.0, 20.0, 40.0),
            Rect::WHOLE,
            Color32::WHITE,
        );
    });
    assert_eq!(access.point(LIST, NodeId(2)), None);
}
