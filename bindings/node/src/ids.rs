//! IDs as JavaScript numbers.

use mcsapi::{WindowId, WorkspaceId};
use mcsapi_nearest::Nearest;
use napi::Error;

use crate::Result;

/// The largest integer a JavaScript number represents exactly.
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// Checks a number from JavaScript; `kind` is what the error calls it.
fn id_value(value: f64, kind: &str) -> Result<u64> {
    if value.fract() == 0.0 && (1.0..=MAX_SAFE_INTEGER).contains(&value) {
        Ok(value.nearest())
    } else {
        Err(Error::new(
            "InvalidArg".to_owned(),
            format!("{kind} ID must be an integer from 1 to Number.MAX_SAFE_INTEGER, got {value}"),
        ))
    }
}

/// The window that a number from JavaScript names.
pub(crate) fn window_id(value: f64) -> Result<WindowId> {
    id_value(value, "window").map(|v| WindowId::new(v).expect("validated nonzero"))
}

/// The workspace that a number from JavaScript names.
pub(crate) fn workspace_id(value: f64) -> Result<WorkspaceId> {
    id_value(value, "workspace").map(|v| WorkspaceId::new(v).expect("validated nonzero"))
}

/// A window's ID as JavaScript gets it. Every ID came in as a safe integer, so
/// it is never negative.
pub(crate) fn window_number(id: WindowId) -> i64 {
    id.get().cast_signed()
}

/// A workspace's ID as JavaScript gets it.
pub(crate) fn workspace_number(id: WorkspaceId) -> i64 {
    id.get().cast_signed()
}
