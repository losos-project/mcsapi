//! The error the specimens that report one show.

/// A made-up failure and where its documentation is.
pub(crate) struct Sample;

impl Sample {
    /// The error the Error Alert specimens show: a diagnostic with a code, help
    /// and a documentation section, under the sentence an app would put first.
    pub(crate) fn error() -> mcsapi_ui::Error {
        let diagnostic = mcsapi_ui::error::miette::MietteDiagnostic::new("no theme named pastel")
            .with_code("mcsapi_theme::not_found")
            .with_help("Pick one of the themes Settings lists, or install pastel.toml.")
            .with_url("docs:icon-theme");
        mcsapi_ui::Error::new(diagnostic).context("Could not apply the theme")
    }

    /// Where the specimens' "Learn more" goes: the documentation the desktop
    /// names, so the button shows only on a desktop that has some.
    pub(crate) fn docs() -> mcsapi_ui::Docs {
        mcsapi_ui::Docs::from_env()
    }
}
