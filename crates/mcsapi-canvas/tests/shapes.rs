//! The triangles shapes become.

use mcsapi_canvas::{
    Canvas, Color32, Input, Mesh, Order, Painter, Pos2, Radii, Rect, Shadow, Stroke, StrokeKind,
    Vec2,
};

struct Drawing;

impl Drawing {
    const BOX: Rect = Rect {
        min: Pos2::new(10.0, 10.0),
        max: Pos2::new(50.0, 30.0),
    };

    fn of(paint: impl FnOnce(Painter)) -> Vec<Mesh> {
        let input = Input {
            screen: Rect::from_min_size(Pos2::ZERO, Vec2::splat(100.0)),
            ..Input::default()
        };
        let drawn = Canvas::default().run(input, |canvas| {
            paint(canvas.painter(Order::Background));
        });
        drawn.meshes().into_iter().map(|mesh| mesh.what).collect()
    }

    /// The box round what is not see-through.
    fn solid(mesh: &Mesh) -> Rect {
        let mut bounds = Rect::NOTHING;
        for vertex in mesh.vertices.iter().filter(|vertex| vertex.color.a() > 0) {
            bounds.extend_with(vertex.pos);
        }
        bounds
    }
}

#[test]
fn a_sharp_box_ends_between_pixels() {
    let near = Drawing::BOX.translate(Vec2::splat(0.3));
    let meshes = Drawing::of(|painter| painter.rect_filled(near, 0.0, Color32::BLACK));
    assert_eq!(meshes[0].bounds(), Drawing::BOX);
    assert_eq!(meshes[0].vertices.len(), 4);
}

#[test]
fn a_rule_is_never_thinner_than_a_pixel() {
    let rule = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(40.0, 0.5));
    let meshes = Drawing::of(|painter| painter.rect_filled(rule, 0.0, Color32::BLACK));
    assert_eq!(meshes[0].bounds().size(), Vec2::new(40.0, 1.0));
    assert_eq!(meshes[0].vertices[0].color.a(), 128);
}

#[test]
fn a_border_stays_on_its_side() {
    let stroke = Stroke::new(2.0, Color32::BLACK);
    for (kind, out) in [
        (StrokeKind::Inside, 0.0),
        (StrokeKind::Middle, 1.0),
        (StrokeKind::Outside, 2.0),
    ] {
        let meshes = Drawing::of(|painter| painter.rect_stroke(Drawing::BOX, 0.0, stroke, kind));
        // Half of the soft edge is on either side of the sharp one.
        let edge = Drawing::BOX.expand(out);
        assert_eq!(Drawing::solid(&meshes[0]), edge.shrink(0.5), "{kind:?}");
        assert_eq!(meshes[0].bounds(), edge.expand(0.5), "{kind:?}");
    }
}

#[test]
fn a_shadow_fades_out_as_far_as_it_is_soft() {
    let shadow = Shadow {
        offset: Vec2::new(0.0, 4.0),
        blur: 12.0,
        color: Color32::BLACK,
    };
    let shape = shadow.as_shape(Drawing::BOX, Radii::default());
    let mesh = Drawing::of(|painter| painter.rect(shape)).remove(0);
    let wanted = Drawing::BOX.translate(shadow.offset).expand(6.0);
    assert!(mesh.bounds().min.distance(wanted.min) < 4.0);
    assert!(mesh.bounds().contains(Pos2::new(30.0, 39.5)));
    assert!(!mesh.bounds().contains(Pos2::new(30.0, 41.0)));
}

#[test]
fn what_is_not_seen_is_not_drawn() {
    let away = Drawing::BOX.translate(Vec2::new(500.0, 0.0));
    let meshes = Drawing::of(|painter| {
        painter.rect_filled(away, 4.0, Color32::BLACK);
        painter.rect_filled(Drawing::BOX, 4.0, Color32::TRANSPARENT);
        painter
            .faded(0.0)
            .rect_filled(Drawing::BOX, 4.0, Color32::BLACK);
        let clipped = painter.with_clip_rect(away);
        clipped.rect_filled(Drawing::BOX, 4.0, Color32::BLACK);
    });
    assert!(meshes.is_empty(), "{meshes:?}");
}
