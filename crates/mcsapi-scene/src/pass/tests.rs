use mcsapi_canvas::Color32;
use smithay::utils::Size;

use super::*;

/// Passes to compare.
struct Boxes;

impl Boxes {
    const CLIP: Rect = Rect {
        min: Pos2::new(0.0, 0.0),
        max: Pos2::new(400.0, 400.0),
    };

    /// A pass of one box mesh per `(x, y, w, h, grey)`.
    fn pass(rects: &[(f32, f32, f32, f32, u8)]) -> Pass {
        let meshes = rects.iter().map(|&(x, y, w, h, grey)| {
            let mut what = Mesh::default();
            let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h));
            let corners = [rect.min, rect.right_top(), rect.left_bottom(), rect.max];
            let [a, b, c, d] =
                corners.map(|at| what.colored_vertex(at, Color32::from_rgb(grey, grey, grey)));
            what.add_triangle(a, b, c);
            what.add_triangle(b, c, d);
            let clip = Self::CLIP;
            Clipped { clip, what }
        });
        Pass(meshes.collect())
    }

    fn print(passes: &[&Pass]) -> Fingerprint {
        let size = Size::<i32, Physical>::from((400, 400));
        Fingerprint::of((size, false), &[], &[], passes.iter().copied())
    }

    fn at(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Physical> {
        Rectangle::new((x, y).into(), (w, h).into())
    }
}

#[test]
fn a_pass_is_drawn_only_in_its_areas() {
    let mut pass = Boxes::pass(&[(0.0, 0.0, 9.0, 9.0, 1), (0.0, 0.0, 9.0, 9.0, 2)]);
    // The screen less a window over its right half, and an area off it.
    pass.keep(&[Boxes::at(0, 0, 50, 400), Boxes::at(500, 0, 10, 10)]);
    let clips: Vec<_> = pass.0.iter().map(|p| p.clip).collect();
    let left = Rect::from_min_max(Pos2::ZERO, Pos2::new(50.0, 400.0));
    assert_eq!(clips, [left, left]);
}

#[test]
fn only_the_meshes_that_changed_are_drawn_again() {
    let bar = (0.0, 0.0, 400.0, 30.0, 10);
    let light = (20.0, 50.0, 40.0, 10.0, 90);
    let before = Boxes::print(&[&Boxes::pass(&[bar, light])]);
    let same = Boxes::print(&[&Boxes::pass(&[bar, light])]);
    assert_eq!(same.changed_since(&before), Some(None));

    // A highlight that moved: the box round where it was and is.
    let moved = Boxes::pass(&[bar, (20.0, 80.0, 40.0, 10.0, 90)]);
    assert_eq!(
        Boxes::print(&[&moved]).changed_since(&before),
        Some(Some(Boxes::at(20, 50, 40, 40)))
    );

    // A mesh inserted in the middle does not take the ones after it.
    let inserted = Boxes::pass(&[bar, (300.0, 300.0, 10.0, 10.0, 200), light]);
    assert_eq!(
        Boxes::print(&[&inserted]).changed_since(&before),
        Some(Some(Boxes::at(300, 300, 10, 10)))
    );

    // Each pass says its own; the boxes merge.
    let other = Boxes::pass(&[(5.0, 5.0, 10.0, 10.0, 7)]);
    let other_then = Boxes::pass(&[(5.0, 5.0, 10.0, 10.0, 8)]);
    let both = Boxes::print(&[&moved, &other_then]);
    let was = Boxes::print(&[&moved, &other]);
    assert_eq!(
        both.changed_since(&was),
        Some(Some(Boxes::at(5, 5, 10, 10)))
    );
}

#[test]
fn a_change_to_the_layout_or_the_passes_redraws_everything() {
    let pass = Boxes::pass(&[(0.0, 0.0, 10.0, 10.0, 1)]);
    let before = Boxes::print(&[&pass]);
    // Another number of passes: a window came or went.
    assert_eq!(Boxes::print(&[&pass, &pass]).changed_since(&before), None);
    let resized = Fingerprint::of((Size::from((800, 400)), false), &[], &[], [&pass]);
    assert_eq!(resized.changed_since(&before), None);
}

#[test]
fn a_moved_pass_is_stretched_and_faded() {
    let window = Geometry::new((100, 100).into(), (400, 200).into());
    let mut pass = Boxes::pass(&[(100.0, 100.0, 400.0, 200.0, 255)]);
    pass.0[0].clip = Rect::from_min_max(Pos2::new(100.0, 100.0), Pos2::new(500.0, 300.0));
    pass.follow(
        window,
        Motion {
            shown: Geometry::new((200, 150).into(), (200, 100).into()),
            opacity: 0,
        },
    );
    let Clipped { clip, what } = &pass.0[0];
    let shown = Rect::from_min_max(Pos2::new(200.0, 150.0), Pos2::new(400.0, 250.0));
    assert_eq!(*clip, shown);
    assert_eq!(what.bounds(), shown);
    assert_eq!(what.vertices[0].color, Color32::TRANSPARENT);
}
