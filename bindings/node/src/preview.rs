//! Placements without a desktop.

use napi_derive::napi;

use crate::{
    Result,
    ids::window_id,
    policy_error,
    types::{Layout, Placement, Rect, placements},
};

/// Computes placements for windows in the given order, without a desktop.
///
/// Useful for previewing a layout or for hosts that track membership
/// themselves. Throws `InvalidGeometry` or `InsufficientSpace`.
#[napi]
pub fn arrange(layout: Layout, bounds: Rect, windows: Vec<f64>) -> Result<Vec<Placement>> {
    let windows = windows
        .into_iter()
        .map(window_id)
        .collect::<Result<Vec<_>>>()?;
    mcsapi::Layout::from(layout)
        .arrange(bounds.into(), windows)
        .map(placements)
        .map_err(policy_error)
}
