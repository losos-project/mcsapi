//! Finding themes on disk and following what they inherit.

use std::path::{Path, PathBuf};

use crate::{ParseError, Parsed, Theme, file};

/// Themes found on disk, by ID (the file name without `.theme`).
///
/// Later directories in the search list are shadowed by earlier ones, like
/// every XDG lookup: a theme in the user's data directory overrides a system
/// theme of the same ID, and both override a built-in theme.
#[derive(Clone, Debug, Default)]
pub struct Library {
    dirs: Vec<PathBuf>,
}

/// Why a theme could not be loaded.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum LoadError {
    /// No directory has the theme and it is not built in.
    #[error("no theme named {0}")]
    #[diagnostic(code(mcsapi_theme::not_found))]
    NotFound(String),
    /// The theme file exists but could not be read.
    #[error("{path}: {1}", path = .0.display())]
    #[diagnostic(code(mcsapi_theme::io))]
    Io(PathBuf, #[source] std::io::Error),
    /// The theme file is not a valid theme.
    #[error("{path}:{1}", path = .0.display())]
    #[diagnostic(code(mcsapi_theme::parse))]
    Parse(PathBuf, #[source] ParseError),
    /// Themes inherit from each other in a loop.
    #[error("theme {0} inherits from itself")]
    #[diagnostic(code(mcsapi_theme::cycle))]
    Cycle(String),
}

/// How deep `inherits` may chain before it is treated as a loop.
const MAX_INHERITANCE: usize = 16;

impl Library {
    /// A library searching `dirs` in order.
    pub fn new(dirs: impl IntoIterator<Item = PathBuf>) -> Self {
        Self {
            dirs: dirs.into_iter().collect(),
        }
    }

    /// A library searching `<app>/themes` under `$XDG_DATA_HOME` (or
    /// `~/.local/share`) and then each of `$XDG_DATA_DIRS` (or
    /// `/usr/local/share:/usr/share`).
    pub fn xdg(app: &str) -> Self {
        let var = |name| std::env::var_os(name).filter(|value| !value.is_empty());
        let home = var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .or_else(|| var("HOME").map(|home| Path::new(&home).join(".local/share")));
        let system = var("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        // `split_paths` panics on wasm32, where the toolkit also runs; the
        // environment is empty there, so all it would split is the default.
        #[cfg(target_family = "wasm")]
        let system: Vec<PathBuf> = system
            .to_string_lossy()
            .split(':')
            .map(PathBuf::from)
            .collect();
        #[cfg(not(target_family = "wasm"))]
        let system = std::env::split_paths(&system);
        let dirs = home
            .into_iter()
            .chain(system.into_iter().filter(|dir| dir.is_absolute()))
            .map(|dir| dir.join(app).join("themes"));
        Self::new(dirs)
    }

    /// The directories searched, most important first.
    #[must_use]
    pub fn dirs(&self) -> &[PathBuf] {
        &self.dirs
    }

    /// The file a theme ID is read from, if any directory has one.
    #[must_use]
    pub fn path(&self, id: &str) -> Option<PathBuf> {
        if !valid_id(id) {
            return None;
        }
        self.dirs
            .iter()
            .map(|dir| dir.join(format!("{id}.theme")))
            .find(|path| path.is_file())
    }

    /// Every theme ID available: files in the search directories, then the
    /// built-in themes, without duplicates and sorted.
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = Theme::BUILTIN.iter().map(|id| (*id).to_owned()).collect();
        for dir in &self.dirs {
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(id) = name.to_str().and_then(|n| n.strip_suffix(".theme")) else {
                    continue;
                };
                if valid_id(id) && !ids.iter().any(|known| known == id) {
                    ids.push(id.to_owned());
                }
            }
        }
        ids.sort();
        ids
    }

    /// Loads a theme by ID, following `inherits`. Files shadow built-in
    /// themes; warnings from every file in the chain are returned too.
    ///
    /// # Errors
    /// When a theme in the chain is missing, unreadable, invalid or its own parent.
    pub fn load(&self, id: &str) -> Result<Parsed, LoadError> {
        self.load_at(id, 0)
    }

    fn load_at(&self, id: &str, depth: usize) -> Result<Parsed, LoadError> {
        if depth > MAX_INHERITANCE {
            return Err(LoadError::Cycle(id.to_owned()));
        }
        let Some(path) = self.path(id) else {
            return Theme::builtin(id)
                .map(|theme| Parsed {
                    theme,
                    warnings: Vec::new(),
                })
                .ok_or_else(|| LoadError::NotFound(id.to_owned()));
        };
        let text = std::fs::read_to_string(&path).map_err(|e| LoadError::Io(path.clone(), e))?;
        let mut inherited = Vec::new();
        let mut failure = None;
        let parsed = file::parse(&text, |parent| {
            // A theme may extend the built-in theme it shadows.
            let result = if parent == id {
                Theme::builtin(parent).ok_or_else(|| LoadError::Cycle(id.to_owned()))
            } else {
                self.load_at(parent, depth + 1).map(|parsed| {
                    inherited.extend(parsed.warnings);
                    parsed.theme
                })
            };
            result.map_err(|error| failure = Some(error)).ok()
        });
        match (parsed, failure) {
            (_, Some(error)) => Err(error),
            (Err(error), None) => Err(LoadError::Parse(path, error)),
            (Ok(mut parsed), None) => {
                inherited.append(&mut parsed.warnings);
                parsed.warnings = inherited;
                Ok(parsed)
            }
        }
    }
}

/// Theme IDs are file names, so they may not contain path separators or
/// start with a dot.
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}
