//! Bringing errors from outside miette in, with a sentence in front.

use std::fmt;

use miette::Diagnostic;

use super::{DocLink, Error, Result};

/// Turns other results into [`Result`]: a sentence in front and, optionally,
/// a documentation section.
pub trait Context<T> {
    /// Puts `message` in front of the error, keeping it as the cause.
    ///
    /// # Errors
    /// When `self` is one.
    fn context(self, message: impl fmt::Display + fmt::Debug + Send + Sync + 'static) -> Result<T>;

    /// Points the error at `doc`.
    ///
    /// # Errors
    /// When `self` is one.
    fn doc(self, doc: DocLink) -> Result<T>;
}

impl<T, E: std::error::Error + Send + Sync + 'static> Context<T> for std::result::Result<T, E> {
    fn context(self, message: impl fmt::Display + fmt::Debug + Send + Sync + 'static) -> Result<T> {
        self.map_err(|error| Error::plain(error).context(message))
    }

    fn doc(self, doc: DocLink) -> Result<T> {
        self.map_err(|error| Error::plain(error).with_doc(doc))
    }
}

impl<T> Context<T> for Result<T> {
    fn context(self, message: impl fmt::Display + fmt::Debug + Send + Sync + 'static) -> Result<T> {
        self.map_err(|error| error.context(message))
    }

    fn doc(self, doc: DocLink) -> Result<T> {
        self.map_err(|error| error.with_doc(doc))
    }
}

/// A plain error as a diagnostic with nothing but its message and source,
/// which is what miette's `IntoDiagnostic` does too, kept here so the
/// conversion needs no generic bound miette does not export.
#[derive(Debug)]
pub(super) struct Plain<E>(pub(super) E);

impl<E: fmt::Display> fmt::Display for Plain<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<E: std::error::Error> std::error::Error for Plain<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0.source()
    }
}

impl<E: std::error::Error> Diagnostic for Plain<E> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_keeps_help_code_and_section_of_a_diagnostic() {
        let diagnostic = miette::MietteDiagnostic::new("no theme named pastel")
            .with_code("mcsapi_theme::not_found")
            .with_help("pick another")
            .with_url("docs:icon-theme");
        let error = Error::new(diagnostic).context("Could not apply the theme");
        assert_eq!(error.to_string(), "Could not apply the theme");
        assert_eq!(
            error.causes().next().unwrap().to_string(),
            "no theme named pastel"
        );
        assert_eq!(error.help().as_deref(), Some("pick another"));
        assert_eq!(error.code().as_deref(), Some("mcsapi_theme::not_found"));
        assert_eq!(error.doc(), Some(&DocLink::new("icon-theme")));
        assert!(!error.is_warning());
    }

    #[test]
    fn context_keeps_the_cause_and_the_section() {
        let error = std::fs::read("/nonexistent")
            .doc(DocLink::new("layout"))
            .context("Could not open /nonexistent")
            .unwrap_err();
        assert_eq!(error.to_string(), "Could not open /nonexistent");
        assert_eq!(error.doc(), Some(&DocLink::new("layout")));
        assert_eq!(error.causes().count(), 1);
        assert!(error.details().contains("Documentation: docs:layout"));
    }
}
