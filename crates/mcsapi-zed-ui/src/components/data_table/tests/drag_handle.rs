//! Dragging a handle between redistributable columns.

use super::{cols_to_str, is_almost_eq, parse_resize_behavior, parse_widths};
use crate::{RedistributableColumnsState, table_row::TableRow};

fn parse(input: &str) -> (Vec<f32>, u16, Option<usize>) {
    let column_index = input.replace('*', "").find('I');
    let (widths, total) = parse_widths(input.replace('I', "|").split('|'));
    (widths, total, column_index)
}

#[track_caller]
fn check(distance: i8, widths: &str, expected: &str, resize_behavior: &str) {
    let (widths, total_1, Some(column_index)) = parse(widths) else {
        panic!("invalid test input: widths should be marked");
    };
    let (expected, total_2, None) = parse(expected) else {
        panic!("invalid test input: expected should not be marked: {expected:?}");
    };
    assert_eq!(
        total_1, total_2,
        "invalid test input: total width not the same"
    );
    let cols = widths.len();
    let resize_behavior_vec = parse_resize_behavior(resize_behavior, total_1, cols);
    let resize_behavior = TableRow::from_vec(resize_behavior_vec, cols);

    let distance = f32::from(distance) / f32::from(total_1);

    let mut widths_table_row = TableRow::from_vec(widths, cols);
    RedistributableColumnsState::drag_column_handle(
        distance,
        column_index,
        &mut widths_table_row,
        &resize_behavior,
    );

    let result_widths = widths_table_row.as_slice();
    let is_eq = is_almost_eq(result_widths, &expected);
    if !is_eq {
        let result_str = cols_to_str(result_widths, total_1);
        let expected_str = cols_to_str(&expected, total_1);
        panic!(
            "resize failed\ncomputed: {result_str}\nexpected: {expected_str}\n\ncomputed values: {result_widths:?}\nexpected values: {expected:?}\n:minimum widths: {resize_behavior:?}"
        );
    }
}

macro_rules! check {
    (columns: $cols:expr, distance: $dist:expr, snapshot: $current:expr, expected: $expected:expr, resizing: $resizing:expr $(,)?) => {
        check($dist, $current, $expected, $resizing);
    };
    ($name:ident, columns: $cols:expr, distance: $dist:expr, snapshot: $current:expr, expected: $expected:expr, minimums: $resizing:expr $(,)?) => {
        #[test]
        fn $name() {
            check($dist, $current, $expected, $resizing);
        }
    };
}

check!(
    basic_right_drag,
    columns: 3,
    distance: 1,
    snapshot: "**|**I**",
    expected: "**|***|*",
    minimums: "X|*|*",
);

check!(
    drag_left_against_mins,
    columns: 5,
    distance: -1,
    snapshot: "*|*|*|*I*******",
    expected: "*|*|*|*|*******",
    minimums: "X|*|*|*|*",
);

check!(
    drag_left,
    columns: 5,
    distance: -2,
    snapshot: "*|*|*|*****I***",
    expected: "*|*|*|***|*****",
    minimums: "X|*|*|*|*",
);
