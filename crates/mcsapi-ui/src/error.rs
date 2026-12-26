//! Errors an app shows the person using it, and the documentation that
//! explains them.
//!
//! [`Error`] is a [`miette::Report`] plus an optional [`DocLink`], a section of
//! the desktop's documentation. A component draws it (`mcsapi-components`'
//! `ErrorAlert`) with the message, its causes, miette's help text and a
//! "Learn more" button that opens the section through [`Docs`]: the copy of
//! the documentation installed on the machine when there is one, the
//! published site otherwise.
//!
//! An error type names its section the way it names its code, with miette's
//! `url` attribute and the `docs:` scheme, so the pointer sits beside the
//! message it explains:
//!
//! ```
//! use mcsapi_ui::error::{DocLink, Error};
//!
//! #[derive(Debug, thiserror::Error, miette::Diagnostic)]
//! #[error("no theme named {0}")]
//! #[diagnostic(
//!     code(example::no_theme),
//!     help("pick one of the themes Settings lists"),
//!     url("docs:icon-theme#where-themes-come-from")
//! )]
//! struct NoTheme(String);
//!
//! let error = Error::new(NoTheme("pastel".into()));
//! assert_eq!(error.to_string(), "no theme named pastel");
//! assert_eq!(
//!     error.doc(),
//!     Some(&DocLink::new("icon-theme").section("where-themes-come-from"))
//! );
//! ```
//!
//! Errors from outside miette (`std::io::Error` and the like) come in through
//! [`Context`], which adds the sentence the person reads first and, if it
//! applies, the section:
//!
//! ```
//! use mcsapi_ui::error::{Context, DocLink, Result};
//!
//! fn open(path: &str) -> Result<String> {
//!     std::fs::read_to_string(path)
//!         .context(format!("Could not open {path}"))
//!         .doc(DocLink::new("layout").section("home"))
//! }
//!
//! let error = open("/nonexistent").unwrap_err();
//! assert_eq!(error.to_string(), "Could not open /nonexistent");
//! assert_eq!(error.causes().count(), 1);
//! ```

use std::fmt;

use miette::Diagnostic;

/// miette, for apps that build diagnostics without depending on it
/// themselves, at the version this module's types use.
pub use miette;

mod context;
mod doc_link;
mod docs;
mod report;

pub use context::Context;
pub use doc_link::DocLink;
pub use docs::Docs;

use context::Plain;

/// A result whose error is shown to the person using the app.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// An error to show the person using the app: a miette report and the
/// documentation section that explains it, if any.
///
/// Like `anyhow::Error`, it is not itself an error type, so `?` turns any
/// [`Diagnostic`] into one.
pub struct Error {
    report: miette::Report,
    doc: Option<DocLink>,
}

impl Error {
    /// Wraps `diagnostic`, taking its documentation section from its
    /// `docs:` URL ([`DocLink::parse`]).
    pub fn new(diagnostic: impl Diagnostic + Send + Sync + 'static) -> Self {
        let doc = diagnostic
            .url()
            .and_then(|url| DocLink::parse(&url.to_string()));
        Self {
            report: miette::Report::new(diagnostic),
            doc,
        }
    }

    /// An error that is only a message, such as a refusal the app decided on
    /// itself.
    pub fn msg(message: impl fmt::Display + fmt::Debug + Send + Sync + 'static) -> Self {
        Self {
            report: miette::Report::msg(message),
            doc: None,
        }
    }

    /// Wraps an error from outside miette, such as an `std::io::Error`,
    /// with its message and causes as they are.
    pub fn plain(error: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self::new(Plain(error))
    }

    /// Wraps a report built elsewhere, taking its section from its `docs:` URL.
    #[must_use]
    pub fn from_report(report: miette::Report) -> Self {
        let doc = report
            .url()
            .and_then(|url| DocLink::parse(&url.to_string()));
        Self { report, doc }
    }

    /// Points the error at `doc`, replacing any section it had.
    #[must_use]
    pub fn with_doc(mut self, doc: DocLink) -> Self {
        self.doc = Some(doc);
        self
    }

    /// Puts `message` in front, keeping this error as its cause and its
    /// section.
    #[must_use]
    pub fn context(self, message: impl fmt::Display + fmt::Debug + Send + Sync + 'static) -> Self {
        Self {
            report: self.report.wrap_err(message),
            doc: self.doc,
        }
    }
}

impl<D: Diagnostic + Send + Sync + 'static> From<D> for Error {
    fn from(diagnostic: D) -> Self {
        Self::new(diagnostic)
    }
}
