//! Hidden columns, and how the others share their space.

use super::super::render_context::column_is_visible;
use crate::{redistribute_hidden_fractions, redistribute_hidden_widths, table_row::TableRow};
use gpui::{DefiniteLength, Length};

fn frac_row(values: &[f32]) -> TableRow<f32> {
    TableRow::from_vec(values.to_vec(), values.len())
}

fn hidden_row(values: &[bool]) -> TableRow<bool> {
    TableRow::from_vec(values.to_vec(), values.len())
}

fn width_row(values: &[f32]) -> TableRow<Length> {
    TableRow::from_vec(
        values
            .iter()
            .map(|fraction| Length::Definite(DefiniteLength::Fraction(*fraction)))
            .collect(),
        values.len(),
    )
}

fn width_fractions(widths: &TableRow<Length>) -> Vec<f32> {
    widths
        .as_slice()
        .iter()
        .map(|length| match length {
            Length::Definite(DefiniteLength::Fraction(fraction)) => *fraction,
            other => panic!("expected fraction, got {other:?}"),
        })
        .collect()
}

#[test]
fn column_is_visible_respects_mask() {
    let filter = Some(hidden_row(&[false, true, false]));
    assert!(column_is_visible(&filter, 0));
    assert!(!column_is_visible(&filter, 1));
    assert!(column_is_visible(&filter, 2));
    // Indices outside the mask default to visible.
    assert!(column_is_visible(&filter, 5));
}

#[test]
fn column_is_visible_without_filter_is_always_visible() {
    let filter: Option<TableRow<bool>> = None;
    assert!(column_is_visible(&filter, 0));
    assert!(column_is_visible(&filter, 100));
}

#[test]
fn redistribute_widths_is_identity_without_hidden_columns() {
    let widths = width_row(&[0.25, 0.25, 0.25, 0.25]);
    assert_eq!(
        width_fractions(&redistribute_hidden_widths(&widths, None)),
        vec![0.25, 0.25, 0.25, 0.25]
    );

    let none_hidden = hidden_row(&[false, false, false, false]);
    assert_eq!(
        width_fractions(&redistribute_hidden_widths(&widths, Some(&none_hidden))),
        vec![0.25, 0.25, 0.25, 0.25]
    );
}

#[test]
fn redistribute_widths_scales_visible_columns_to_fill() {
    let widths = width_row(&[0.25, 0.25, 0.25, 0.25]);
    let hidden = hidden_row(&[false, true, false, false]);
    let result = width_fractions(&redistribute_hidden_widths(&widths, Some(&hidden)));

    // The hidden column keeps its stored width rather than being zeroed out (it is simply
    // not rendered), so its width is restored intact when it is shown again.
    assert_eq!(result[1], 0.25);
    // The visible columns expand to fill the container.
    let visible_sum: f32 = result[0] + result[2] + result[3];
    assert!(
        (visible_sum - 1.0).abs() < 1e-6,
        "visible sum was {visible_sum}"
    );
    // Equal initial fractions stay equal after redistribution.
    assert!((result[0] - result[2]).abs() < 1e-6);
    assert!((result[0] - result[3]).abs() < 1e-6);
}

#[test]
fn redistribute_fractions_scales_visible_columns_to_fill() {
    let fractions = frac_row(&[0.25, 0.25, 0.25, 0.25]);
    let hidden = hidden_row(&[false, true, false, false]);
    let result = redistribute_hidden_fractions(&fractions, Some(&hidden));
    let result = result.as_slice();

    assert_eq!(result[1], 0.25);
    let visible_sum: f32 = result[0] + result[2] + result[3];
    assert!(
        (visible_sum - 1.0).abs() < 1e-6,
        "visible sum was {visible_sum}"
    );
}

#[test]
fn redistribute_fractions_is_identity_without_hidden_columns() {
    let fractions = frac_row(&[0.2, 0.3, 0.5]);
    assert_eq!(
        redistribute_hidden_fractions(&fractions, None).as_slice(),
        &[0.2, 0.3, 0.5]
    );
}
