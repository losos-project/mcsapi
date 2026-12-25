//! IDs as JavaScript numbers.

use mcsapi::{WindowId, WorkspaceId};
use napi::Error;

use crate::Result;

/// The largest integer a JavaScript number represents exactly.
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn id_value(value: f64, kind: &str) -> Result<u64> {
    if value.fract() == 0.0 && (1.0..=MAX_SAFE_INTEGER).contains(&value) {
        Ok(value as u64)
    } else {
        Err(Error::new(
            "InvalidArg".to_owned(),
            format!("{kind} ID must be an integer from 1 to Number.MAX_SAFE_INTEGER, got {value}"),
        ))
    }
}

pub(crate) fn window_id(value: f64) -> Result<WindowId> {
    id_value(value, "window").map(|v| WindowId::new(v).expect("validated nonzero"))
}

pub(crate) fn workspace_id(value: f64) -> Result<WorkspaceId> {
    id_value(value, "workspace").map(|v| WorkspaceId::new(v).expect("validated nonzero"))
}
