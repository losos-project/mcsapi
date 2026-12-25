//! Command-line front end for x2mcsapi.

use std::io::IsTerminal;
use std::process::ExitCode;

use tracing_subscriber::EnvFilter;

mod cli;

/// Logs to standard error, which is free: standard output carries the
/// generated targets and the paths `install` wrote. `RUST_LOG` filters, and
/// `info` applies when it is unset or invalid.
fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        // A journal or a pipe gets plain text, without colour escapes.
        .with_ansi(std::io::stderr().is_terminal())
        .init();
}

/// Keeps `ExitCode` rather than `miette::Result`: `run` passes the program's
/// own exit status through, and usage errors exit with 2.
fn main() -> ExitCode {
    init_tracing();
    // The usage text in a report's help is laid out already; rewrapped to the
    // terminal it would break mid-line.
    let _ = miette::set_hook(Box::new(|_| {
        Box::new(miette::MietteHandlerOpts::new().wrap_lines(false).build())
    }));
    match cli::run() {
        Ok(code) => code,
        Err(error) => {
            let code = error.exit_code();
            eprintln!("{:?}", miette::Report::new(error));
            code
        }
    }
}
