//! What an [`Error`] says: its causes, help, code and full report.

use std::fmt::{self, Write as _};

use super::{DocLink, Error};

impl Error {
    /// The documentation section that explains this error.
    #[must_use]
    pub fn doc(&self) -> Option<&DocLink> {
        self.doc.as_ref()
    }

    /// The report: severity, code, help and the full chain.
    #[must_use]
    pub fn report(&self) -> &miette::Report {
        &self.report
    }

    /// The causes under the message, outermost first.
    pub fn causes(&self) -> impl Iterator<Item = &(dyn std::error::Error + 'static)> {
        self.report.chain().skip(1)
    }

    /// miette's help text: what the person can do about it.
    #[must_use]
    pub fn help(&self) -> Option<String> {
        self.report.help().map(|help| help.to_string())
    }

    /// The diagnostic code, such as `mcsapi_theme::not_found`.
    #[must_use]
    pub fn code(&self) -> Option<String> {
        self.report.code().map(|code| code.to_string())
    }

    /// Whether this is a warning rather than an error. Diagnostics without a
    /// severity are errors.
    #[must_use]
    pub fn is_warning(&self) -> bool {
        matches!(
            self.report.severity(),
            Some(miette::Severity::Warning | miette::Severity::Advice)
        )
    }

    /// The whole report as plain text, without colors or box drawing, for
    /// copying into a bug report or reading with a screen reader.
    #[must_use]
    pub fn details(&self) -> String {
        let mut text = String::new();
        // Writing into a String cannot fail.
        let _ =
            miette::NarratableReportHandler::new().render_report(&mut text, self.report.as_ref());
        if let Some(doc) = &self.doc {
            let _ = writeln!(text, "Documentation: {doc}");
        }
        text
    }

    /// The report, dropping the section.
    #[must_use]
    pub fn into_report(self) -> miette::Report {
        self.report
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.report, f)
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.report, f)?;
        if let Some(doc) = &self.doc {
            write!(f, "\nDocumentation: {doc}")?;
        }
        Ok(())
    }
}
