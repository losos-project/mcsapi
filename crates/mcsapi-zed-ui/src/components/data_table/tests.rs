//! Tests of the data table's columns, with the drawings that they use as input.

mod column_filter;
mod drag_handle;
mod drag_with_hidden_columns;
mod reset_column_size;
mod resizable_drag;

use crate::TableResizeBehavior;
use mcsapi_nearest::Nearest;

fn is_almost_eq(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6)
}

/// The share that each drawn column has of all of them, and how many characters they have together.
fn parse_widths<'a>(columns: impl Iterator<Item = &'a str>) -> (Vec<f32>, u16) {
    let widths: Vec<u16> = columns.map(width_of).collect();
    let total = widths.iter().sum();
    let shares = widths
        .iter()
        .map(|&width| f32::from(width) / f32::from(total))
        .collect();
    (shares, total)
}

fn width_of(column: &str) -> u16 {
    u16::try_from(column.len()).expect("a drawn column is short")
}

fn cols_to_str(cols: &[f32], total_size: u16) -> String {
    cols.iter()
        .map(|share| "*".repeat((share * f32::from(total_size)).round().nearest()))
        .collect::<Vec<String>>()
        .join("|")
}

fn parse_resize_behavior(
    input: &str,
    total_size: u16,
    expected_cols: usize,
) -> Vec<TableResizeBehavior> {
    let mut resize_behavior = Vec::with_capacity(expected_cols);
    for col in input.split('|') {
        if col.starts_with('X') || col.is_empty() {
            resize_behavior.push(TableResizeBehavior::None);
        } else if col.starts_with('*') {
            resize_behavior.push(TableResizeBehavior::MinSize(
                f32::from(width_of(col)) / f32::from(total_size),
            ));
        } else {
            panic!("invalid test input: unrecognized resize behavior: {col}");
        }
    }

    assert!(
        resize_behavior.len() == expected_cols,
        "invalid test input: expected {} columns, got {}",
        expected_cols,
        resize_behavior.len()
    );
    resize_behavior
}

mod pin_layout {
    use super::super::render_context::is_pinned_layout;

    #[test]
    fn zero_pinned_falls_back_to_single_section() {
        assert!(!is_pinned_layout(0, 5));
    }

    #[test]
    fn all_pinned_falls_back_to_single_section() {
        assert!(!is_pinned_layout(5, 5));
    }

    #[test]
    fn more_than_total_falls_back_to_single_section() {
        assert!(!is_pinned_layout(6, 5));
    }

    #[test]
    fn partial_pinning_uses_split_layout() {
        assert!(is_pinned_layout(1, 5));
        assert!(is_pinned_layout(2, 5));
        assert!(is_pinned_layout(4, 5));
    }
}
