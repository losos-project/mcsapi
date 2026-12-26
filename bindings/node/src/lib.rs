//! Node.js bindings for mcsapi, so a TypeScript host can drive desktop policy.
//!
//! IDs cross the boundary as JavaScript numbers. They must be positive safe
//! integers (1 to 2^53 - 1), so every ID round-trips without precision loss.
//! Policy errors are thrown as `Error`s whose `code` names the Rust variant.

#![deny(missing_docs, clippy::missing_docs_in_private_items)]

mod desktop;
mod ids;
mod types;

// A test build registers nothing with Node, so nothing would use this there.
#[cfg(not(test))]
mod preview;

use napi::Error;

/// A result whose error carries a string `code`, such as `UnknownWindow`.
type Result<T> = std::result::Result<T, Error<String>>;

/// An error of the policy, with its variant as the `code`.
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
