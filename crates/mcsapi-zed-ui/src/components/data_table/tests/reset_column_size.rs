//! Resetting a redistributable column to its first width.

use super::{cols_to_str, is_almost_eq, parse_resize_behavior};
use crate::{RedistributableColumnsState, table_row::TableRow};

fn parse(input: &str) -> (Vec<f32>, f32, Option<usize>) {
    let mut widths = Vec::new();
    let mut column_index = None;
    for (index, col) in input.split('|').enumerate() {
        widths.push(col.len() as f32);
        if col.starts_with('X') {
            column_index = Some(index);
        }
    }

    for w in &widths {
        assert!(w.is_finite(), "incorrect number of columns");
    }
    let total = widths.iter().sum::<f32>();
    for width in &mut widths {
        *width /= total;
    }
    (widths, total, column_index)
}

#[track_caller]
fn check_reset_size(initial_sizes: &str, widths: &str, expected: &str, resize_behavior: &str) {
    let (initial_sizes, total_1, None) = parse(initial_sizes) else {
        panic!("invalid test input: initial sizes should not be marked");
    };
    let (widths, total_2, Some(column_index)) = parse(widths) else {
        panic!("invalid test input: widths should be marked");
    };
    assert_eq!(
        total_1, total_2,
        "invalid test input: total width not the same {total_1}, {total_2}"
    );
    let (expected, total_3, None) = parse(expected) else {
        panic!("invalid test input: expected should not be marked: {expected:?}");
    };
    assert_eq!(
        total_2, total_3,
        "invalid test input: total width not the same"
    );
    let cols = initial_sizes.len();
    let resize_behavior_vec = parse_resize_behavior(resize_behavior, total_1, cols);
    let resize_behavior = TableRow::from_vec(resize_behavior_vec, cols);
    let result = RedistributableColumnsState::reset_to_initial_size(
        column_index,
        TableRow::from_vec(widths, cols),
        TableRow::from_vec(initial_sizes, cols),
        &resize_behavior,
    );
    let result_slice = result.as_slice();
    let is_eq = is_almost_eq(result_slice, &expected);
    if !is_eq {
        let result_str = cols_to_str(result_slice, total_1);
        let expected_str = cols_to_str(&expected, total_1);
        panic!(
            "resize failed\ncomputed: {result_str}\nexpected: {expected_str}\n\ncomputed values: {result_slice:?}\nexpected values: {expected:?}\n:minimum widths: {resize_behavior:?}"
        );
    }
}

macro_rules! check_reset_size {
    (columns: $cols:expr, starting: $initial:expr, snapshot: $current:expr, expected: $expected:expr, resizing: $resizing:expr $(,)?) => {
        check_reset_size($initial, $current, $expected, $resizing);
    };
    ($name:ident, columns: $cols:expr, starting: $initial:expr, snapshot: $current:expr, expected: $expected:expr, minimums: $resizing:expr $(,)?) => {
        #[test]
        fn $name() {
            check_reset_size($initial, $current, $expected, $resizing);
        }
    };
}

check_reset_size!(
    basic_right,
    columns: 5,
    starting: "**|**|**|**|**",
    snapshot: "**|**|X|***|**",
    expected: "**|**|**|**|**",
    minimums: "X|*|*|*|*",
);

check_reset_size!(
    basic_left,
    columns: 5,
    starting: "**|**|**|**|**",
    snapshot: "**|**|***|X|**",
    expected: "**|**|**|**|**",
    minimums: "X|*|*|*|**",
);

check_reset_size!(
    squashed_left_reset_col2,
    columns: 6,
    starting: "*|***|**|**|****|*",
    snapshot: "*|*|X|*|*|********",
    expected: "*|*|**|*|*|*******",
    minimums: "X|*|*|*|*|*",
);

check_reset_size!(
    grow_cascading_right,
    columns: 6,
    starting: "*|***|****|**|***|*",
    snapshot: "*|***|X|**|**|*****",
    expected: "*|***|****|*|*|****",
    minimums: "X|*|*|*|*|*",
);

check_reset_size!(
   squashed_right_reset_col4,
   columns: 6,
   starting: "*|***|**|**|****|*",
   snapshot: "*|********|*|*|X|*",
   expected: "*|*****|*|*|****|*",
   minimums: "X|*|*|*|*|*",
);

check_reset_size!(
    reset_col6_right,
    columns: 6,
    starting: "*|***|**|***|***|**",
    snapshot: "*|***|**|***|**|XXX",
    expected: "*|***|**|***|***|**",
    minimums: "X|*|*|*|*|*",
);

check_reset_size!(
    reset_col6_left,
    columns: 6,
    starting: "*|***|**|***|***|**",
    snapshot: "*|***|**|***|****|X",
    expected: "*|***|**|***|***|**",
    minimums: "X|*|*|*|*|*",
);

check_reset_size!(
    last_column_grow_cascading,
    columns: 6,
    starting: "*|***|**|**|**|***",
    snapshot: "*|*******|*|**|*|X",
    expected: "*|******|*|*|*|***",
    minimums: "X|*|*|*|*|*",
);

check_reset_size!(
    goes_left_when_left_has_extreme_diff,
    columns: 6,
    starting: "*|***|****|**|**|***",
    snapshot: "*|********|X|*|**|**",
    expected: "*|*****|****|*|**|**",
    minimums: "X|*|*|*|*|*",
);

check_reset_size!(
    basic_shrink_right,
    columns: 6,
    starting: "**|**|**|**|**|**",
    snapshot: "**|**|XXX|*|**|**",
    expected: "**|**|**|**|**|**",
    minimums: "X|*|*|*|*|*",
);

check_reset_size!(
    shrink_should_go_left,
    columns: 6,
    starting: "*|***|**|*|*|*",
    snapshot: "*|*|XXX|**|*|*",
    expected: "*|**|**|**|*|*",
    minimums: "X|*|*|*|*|*",
);

check_reset_size!(
    shrink_should_go_right,
    columns: 6,
    starting: "*|***|**|**|**|*",
    snapshot: "*|****|XXX|*|*|*",
    expected: "*|****|**|**|*|*",
    minimums: "X|*|*|*|*|*",
);
