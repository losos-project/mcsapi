//! Why x2mcsapi stopped, and the exit status that says so.

use std::{path::PathBuf, process::ExitCode};

use super::USAGE;

/// Why x2mcsapi stopped.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub(crate) enum Error {
    /// The command line is wrong; the usage text is the help.
    #[error("{message}")]
    #[diagnostic(code(x2mcsapi::usage))]
    Usage {
        message: String,
        #[help]
        usage: &'static str,
    },
    #[error("cannot read theme file {name}")]
    #[diagnostic(code(x2mcsapi::theme_read))]
    ThemeRead {
        name: String,
        #[source]
        source: std::io::Error,
    },
    #[error("theme file {name} is invalid")]
    #[diagnostic(code(x2mcsapi::theme_parse))]
    ThemeParse {
        name: String,
        #[source]
        source: mcsapi_theme::ParseError,
    },
    #[error(transparent)]
    #[diagnostic(transparent)]
    Theme(#[from] mcsapi_theme::LoadError),
    #[error("cannot write to {}", dir.display())]
    #[diagnostic(code(x2mcsapi::write))]
    Write {
        dir: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot run {program}")]
    #[diagnostic(code(x2mcsapi::run))]
    Run {
        program: String,
        #[source]
        source: std::io::Error,
    },
}

impl Error {
    pub(crate) fn usage(message: impl Into<String>) -> Self {
        Self::Usage {
            message: message.into(),
            usage: USAGE,
        }
    }

    /// Usage errors exit with 2, like other command-line tools, so a script
    /// can tell a wrong invocation from a failed one.
    pub(crate) fn exit_code(&self) -> ExitCode {
        match self {
            Self::Usage { .. } => ExitCode::from(2),
            _ => ExitCode::FAILURE,
        }
    }
}
