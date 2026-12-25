//! Dragging a handle of a column that has its own width.

use crate::{ResizableColumnsState, TableResizeBehavior};
use gpui::{AbsoluteLength, px};

const REM: f32 = 16.;

fn state(widths_px: &[f32], behavior: Vec<TableResizeBehavior>) -> ResizableColumnsState {
    let widths: Vec<AbsoluteLength> = widths_px
        .iter()
        .map(|w| AbsoluteLength::Pixels(px(*w)))
        .collect();
    ResizableColumnsState::new(widths.len(), widths, behavior)
}

fn widths_px(state: &ResizableColumnsState) -> Vec<f32> {
    state
        .widths
        .as_slice()
        .iter()
        .map(|w| f32::from(w.to_pixels(px(REM))))
        .collect()
}

#[test]
fn drag_first_column_right() {
    let mut s = state(&[100., 100., 100.], vec![TableResizeBehavior::None; 3]);
    s.drag_to(0, px(150.), px(REM));
    assert_eq!(widths_px(&s), vec![150., 100., 100.]);
}

#[test]
fn drag_middle_column_right() {
    let mut s = state(&[100., 100., 100.], vec![TableResizeBehavior::None; 3]);
    s.drag_to(1, px(250.), px(REM));
    assert_eq!(widths_px(&s), vec![100., 150., 100.]);
}

#[test]
fn drag_does_not_affect_other_columns() {
    let mut s = state(&[100., 100., 100.], vec![TableResizeBehavior::None; 3]);
    s.drag_to(1, px(280.), px(REM));
    let w = widths_px(&s);
    assert_eq!(w[0], 100.);
    assert_eq!(w[2], 100.);
}

#[test]
fn drag_below_min_clamps_to_min_size() {
    // MinSize(2.0) with rem=16 → min_px = 32
    let mut s = state(
        &[100., 100.],
        vec![TableResizeBehavior::MinSize(2.0), TableResizeBehavior::None],
    );
    s.drag_to(0, px(5.), px(REM));
    assert_eq!(widths_px(&s), vec![32., 100.]);
}

#[test]
fn drag_x_below_left_edge_clamps_via_min() {
    // drag_x < left_edge would yield negative width; min clamping must catch it.
    let mut s = state(
        &[100., 100.],
        vec![TableResizeBehavior::MinSize(1.0), TableResizeBehavior::None],
    );
    s.drag_to(0, px(-50.), px(REM));
    assert_eq!(widths_px(&s), vec![16., 100.]);
}

#[test]
fn pinned_and_scrollable_width_split() {
    let s = state(&[100., 100., 100.], vec![TableResizeBehavior::None; 3]);
    assert_eq!(f32::from(s.pinned_width(2, px(REM))), 200.);
    assert_eq!(f32::from(s.scrollable_width(2, px(REM))), 100.);
}
