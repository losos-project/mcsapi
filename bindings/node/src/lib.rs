//! Node.js bindings for mcsapi, so a TypeScript host can drive desktop policy.
//!
//! IDs cross the boundary as JavaScript numbers. They must be positive safe
//! integers (1 to 2^53 - 1), so every ID round-trips without precision loss.
//! Policy errors are thrown as `Error`s whose `code` names the Rust variant.

#![deny(missing_docs)]

mod desktop;
mod ids;
mod types;

use napi::Error;
use napi_derive::napi;

pub use desktop::Desktop;
use ids::window_id;
use types::placements;
pub use types::{Layout, Placement, Rect, WorkspaceState};

/// A result whose error carries a string `code`, such as `UnknownWindow`.
type Result<T> = std::result::Result<T, Error<String>>;

fn policy_error(error: mcsapi::Error) -> Error<String> {
    let code = match error {
        mcsapi::Error::NoWorkspaces => "NoWorkspaces",
        mcsapi::Error::DuplicateWorkspace(_) => "DuplicateWorkspace",
        mcsapi::Error::UnknownWorkspace(_) => "UnknownWorkspace",
        mcsapi::Error::DuplicateWindow(_) => "DuplicateWindow",
        mcsapi::Error::UnknownWindow(_) => "UnknownWindow",
        mcsapi::Error::InvalidGeometry => "InvalidGeometry",
        mcsapi::Error::InsufficientSpace => "InsufficientSpace",
        _ => "PolicyError",
    };
    Error::new(code.to_owned(), error.to_string())
}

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
