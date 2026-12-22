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
//!
//! The `egui` feature adds what a compositor's egui chrome needs: `click`,
//! which keeps clicks on the input's clock when frames are slow, `gesture`,
//! which hands it touchpad gestures, and the shell `Theme` as egui colors.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "egui")]
pub mod click;
pub mod controls;
pub mod dialog;
pub mod error;
#[cfg(feature = "egui")]
pub mod gesture;
#[cfg(feature = "egui")]
mod shell;

#[cfg(feature = "egui")]
pub use click::ClickTiming;
#[cfg(feature = "egui")]
pub use egui;
pub use error::{Context, DocLink, Docs, Error, Result};
#[cfg(feature = "egui")]
pub use gesture::GestureEvent;
pub use mcsapi_theme as theme;
#[cfg(feature = "egui")]
pub use shell::{Theme, paint_focus_ring};
