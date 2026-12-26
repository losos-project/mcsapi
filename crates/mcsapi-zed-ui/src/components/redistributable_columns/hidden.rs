//! Shares the width of hidden columns among the visible ones.

use gpui::{DefiniteLength, Length};

use crate::components::data_table::table_row::TableRow;

/// Returns `true` when the column at `idx` is hidden by `hidden`.
#[must_use]
pub fn is_column_hidden(hidden: Option<&TableRow<bool>>, idx: usize) -> bool {
    hidden
        .and_then(|mask| mask.get(idx).copied())
        .unwrap_or(false)
}

/// Redistributes the fractional width budget of hidden columns across the visible columns so the
/// visible columns fill the container instead of leaving a gap. Hidden columns keep their stored
/// width (they are never rendered, so the value is not shown) and `Absolute` widths are left
/// untouched. Returns the widths unchanged when no column is hidden.
#[must_use]
pub fn redistribute_hidden_widths(
    widths: &TableRow<Length>,
    hidden: Option<&TableRow<bool>>,
) -> TableRow<Length> {
    if !(0..widths.cols()).any(|idx| is_column_hidden(hidden, idx)) {
        return widths.clone();
    }

    let mut total_fraction_sum = 0.0;
    let mut visible_fraction_sum = 0.0;
    for (idx, width) in widths.as_slice().iter().enumerate() {
        if let Length::Definite(DefiniteLength::Fraction(fraction)) = width {
            total_fraction_sum += *fraction;
            if !is_column_hidden(hidden, idx) {
                visible_fraction_sum += *fraction;
            }
        }
    }
    let scale = if visible_fraction_sum > 0.0 {
        total_fraction_sum / visible_fraction_sum
    } else {
        1.0
    };

    let scaled: Vec<Length> = widths
        .as_slice()
        .iter()
        .enumerate()
        .map(|(idx, width)| match width {
            Length::Definite(DefiniteLength::Fraction(fraction))
                if !is_column_hidden(hidden, idx) =>
            {
                Length::Definite(DefiniteLength::Fraction(fraction * scale))
            }
            other => *other,
        })
        .collect();
    TableRow::from_vec(scaled, widths.cols())
}

/// Fraction-valued counterpart of [`redistribute_hidden_widths`].
#[must_use]
pub fn redistribute_hidden_fractions(
    fractions: &TableRow<f32>,
    hidden: Option<&TableRow<bool>>,
) -> TableRow<f32> {
    if !(0..fractions.cols()).any(|idx| is_column_hidden(hidden, idx)) {
        return fractions.clone();
    }

    let total_sum: f32 = fractions.as_slice().iter().sum();
    let visible_sum: f32 = fractions
        .as_slice()
        .iter()
        .enumerate()
        .filter(|(idx, _)| !is_column_hidden(hidden, *idx))
        .map(|(_, fraction)| *fraction)
        .sum();
    let scale = if visible_sum > 0.0 {
        total_sum / visible_sum
    } else {
        1.0
    };

    let scaled: Vec<f32> = fractions
        .as_slice()
        .iter()
        .enumerate()
        .map(|(idx, fraction)| {
            if is_column_hidden(hidden, idx) {
                *fraction
            } else {
                fraction * scale
            }
        })
        .collect();
    TableRow::from_vec(scaled, fractions.cols())
}
