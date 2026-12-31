//! The command line: what it takes and what each command does.

use std::path::PathBuf;
use std::process::{Command, ExitCode};

use tracing::warn;
use x2mcsapi::Style;

mod error;

use error::Error;

const USAGE: &str = "\
Usage: x2mcsapi [--theme ID|FILE] COMMAND

  --theme ID|FILE
      Style from this theme: a theme file, or the ID of one under
      derisk/themes in an XDG data directory, or a built-in theme
      (derisk-dark, derisk-light, derisk-high-contrast). Default: derisk-dark.

Commands:
  x2mcsapi print <css|script|userscript|gtk3|gtk4|libadwaita|qt|
                  kvantum|kvantum-svg>
      Print one generated target to standard output.
  x2mcsapi theme [DIR]
      Write one theme folder for GTK 3, GTK 4 and Kvantum in DIR (default:
      ~/.themes), in place of an earlier one, and print its name. GTK's part
      builds on adw-gtk3 if $XDG_DATA_DIRS has it.
  x2mcsapi install [DIR]
      Write every target under DIR (default: $XDG_DATA_HOME or ~/.local/share).
  x2mcsapi run [--qt] [--electron] -- PROGRAM [ARGS...]
      Install, then start PROGRAM with the GTK theme selected. With --qt, also
      pass the Qt style sheet with -stylesheet. With --electron, inject the
      theme into every window and webview of an Electron or Chromium app.";

fn data_home() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
}

/// Loads `--theme`'s argument: a path when it names an existing file,
/// otherwise a theme ID.
fn load_theme(name: &str) -> Result<Style, Error> {
    let library = mcsapi_theme::Library::xdg("derisk");
    let path = std::path::Path::new(name);
    let parsed = if path.is_file() {
        let text = std::fs::read_to_string(path).map_err(|source| Error::ThemeRead {
            name: name.to_owned(),
            source,
        })?;
        mcsapi_theme::Theme::parse(&text, |id| library.load(id).ok().map(|p| p.theme)).map_err(
            |source| Error::ThemeParse {
                name: name.to_owned(),
                source,
            },
        )?
    } else {
        library.load(name)?
    };
    for warning in &parsed.warnings {
        warn!(theme = %name, line = warning.line, "{}", warning.message);
    }
    Ok(Style::from_spec(&parsed.theme))
}

/// Writes the theme folder in `dir`, or in `~/.themes`, and gives its name.
fn write_folder(style: &Style, dir: Option<&String>) -> Result<String, Error> {
    let home = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".themes"));
    let Some(dir) = dir.map(PathBuf::from).or(home) else {
        return Err(Error::usage("no DIR given and HOME is not set"));
    };
    let data_dirs = std::env::var_os("XDG_DATA_DIRS")
        .filter(|dirs| !dirs.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let data_dirs: Vec<PathBuf> = std::env::split_paths(&data_dirs).collect();
    let folder = x2mcsapi::ThemeFolder::new(style, "x2mcsapi", &data_dirs)
        .and_then(|folder| folder.write(&dir).map(|()| folder))
        .map_err(|source| Error::Write { dir, source })?;
    Ok(folder.name().to_owned())
}

pub(crate) fn run() -> Result<ExitCode, Error> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let style = if args.first().map(String::as_str) == Some("--theme") {
        let Some(name) = args.get(1).cloned() else {
            return Err(Error::usage("--theme needs a theme ID or file"));
        };
        args.drain(..2);
        load_theme(&name)?
    } else {
        Style::default()
    };
    match args.first().map(String::as_str) {
        Some("print") => {
            let text = match args.get(1).map(String::as_str) {
                Some("css") => x2mcsapi::web_css(&style),
                Some("script") => x2mcsapi::inject_script(&style),
                Some("userscript") => x2mcsapi::userscript(&style),
                Some("gtk3") => x2mcsapi::gtk_css(&style),
                Some("gtk4") => x2mcsapi::gtk4_css(&style),
                Some("libadwaita") => x2mcsapi::libadwaita_css(std::slice::from_ref(&style)),
                Some("qt") => x2mcsapi::qt_stylesheet(&style),
                Some("kvantum") => x2mcsapi::kvantum_config(&style),
                Some("kvantum-svg") => x2mcsapi::kvantum_svg(&style),
                _ => return Err(Error::usage("print needs a target")),
            };
            print!("{text}");
            Ok(ExitCode::SUCCESS)
        }
        Some("theme") => {
            println!("{}", write_folder(&style, args.get(1))?);
            Ok(ExitCode::SUCCESS)
        }
        Some("install") => {
            let Some(dir) = args.get(1).map(PathBuf::from).or_else(data_home) else {
                return Err(Error::usage(
                    "no DIR given and neither XDG_DATA_HOME nor HOME is set",
                ));
            };
            let paths =
                x2mcsapi::install(&style, &dir).map_err(|source| Error::Write { dir, source })?;
            for path in paths {
                println!("{}", path.display());
            }
            Ok(ExitCode::SUCCESS)
        }
        Some("run") => {
            let Some(separator) = args.iter().position(|arg| arg == "--") else {
                return Err(Error::usage("run needs -- PROGRAM"));
            };
            let (mut qt, mut electron) = (false, false);
            for flag in &args[1..separator] {
                match flag.as_str() {
                    "--qt" => qt = true,
                    "--electron" => electron = true,
                    _ => return Err(Error::usage(format!("unknown run option {flag}"))),
                }
            }
            let Some((program, program_args)) = args[separator + 1..].split_first() else {
                return Err(Error::usage("run needs -- PROGRAM"));
            };
            let Some(dir) = data_home() else {
                return Err(Error::usage("neither XDG_DATA_HOME nor HOME is set"));
            };
            if let Err(source) = x2mcsapi::install(&style, &dir) {
                return Err(Error::Write { dir, source });
            }
            let mut extra: Vec<std::ffi::OsString> = Vec::new();
            if qt {
                extra.push("-stylesheet".into());
                extra.push(dir.join("qt/x2mcsapi.qss").into());
            }
            let all_args = program_args.iter().map(Into::into).chain(extra);
            let mut command = if electron {
                x2mcsapi::electron::command(program)
            } else {
                Command::new(program)
            };
            command.args(all_args).env("GTK_THEME", "x2mcsapi");
            let child = if electron {
                x2mcsapi::electron::spawn(command, x2mcsapi::inject_script(&style))
            } else {
                command.spawn()
            };
            let status = child
                .and_then(|mut child| child.wait())
                .map_err(|source| Error::Run {
                    program: program.clone(),
                    source,
                })?;
            Ok(status
                .code()
                .and_then(|code| u8::try_from(code).ok())
                .map_or(ExitCode::FAILURE, ExitCode::from))
        }
        Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(Error::usage("unknown command")),
    }
}
