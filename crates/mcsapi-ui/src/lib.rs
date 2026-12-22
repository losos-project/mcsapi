//! What the apps and dialogs of an mcsapi desktop share, whichever toolkit
//! draws them.
//!
//! [`error`] is the [`Result`] apps report failures with: a miette report
//! that knows which section of the desktop's documentation explains it, for
//! `mcsapi-components-gpui`'s `ErrorAlert` to draw with a "Learn more" button.
//!
//! [`dialog`] describes a dialog apart from its toolkit: the window it is
//! modal to, as a portal names it, and the actions in its button row.
//!
//! [`controls`] names the variants and sizes components come in.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod controls;
pub mod dialog;
pub mod error;

pub use error::{Context, DocLink, Docs, Error, Result};
pub use mcsapi_theme as theme;
