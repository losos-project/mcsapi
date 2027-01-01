//! One theme folder that GTK 3, GTK 4 and Kvantum all read.

use std::ffi::OsStr;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

use mcsapi_theme::Scheme;

use crate::{GtkVersion, Style, gtk_theme_css, kvantum_config, kvantum_svg};

/// The files of a theme folder such as `~/.themes/<name>/`, and its name.
///
/// The name changes with what is in the folder. Running GTK apps load a theme
/// only when its name is another one, so this is what makes them follow.
#[derive(Clone, Debug)]
pub struct ThemeFolder {
    prefix: String,
    name: String,
    files: Vec<(PathBuf, Vec<u8>)>,
}

impl ThemeFolder {
    /// The folder for `style`, named `<prefix>-<hash>`.
    ///
    /// GTK's part is built on the adw-gtk3 theme found in `data_dirs`, which
    /// is copied so that sandboxed apps need no other folder, or else on the
    /// theme inside GTK.
    ///
    /// # Errors
    ///
    /// When adw-gtk3 is there but cannot be read.
    pub fn new(style: &Style, prefix: &str, data_dirs: &[PathBuf]) -> io::Result<Self> {
        let mut files = Vec::new();
        for version in GtkVersion::ALL {
            let folder = Path::new(version.folder());
            let base = Self::shipped(style.scheme, version, data_dirs);
            let address = if let Some(base) = &base {
                Self::collect(base, &folder.join("base"), &mut files)?;
                "base/gtk.css"
            } else {
                version.built_in(style.scheme)
            };
            let css = gtk_theme_css(style, version, address);
            files.push((folder.join("gtk.css"), css.into_bytes()));
            // What GTK looks for when it is told of dark or of more contrast.
            // Without the file GTK 4 takes its own theme.
            for name in ["gtk-dark.css", "gtk-hc.css", "gtk-hc-dark.css"] {
                files.push((folder.join(name), b"@import url(\"gtk.css\");\n".to_vec()));
            }
        }
        let (config, picture) = (kvantum_config(style), kvantum_svg(style));
        let mut hasher = DefaultHasher::new();
        (&files, &config, &picture).hash(&mut hasher);
        let name = format!("{prefix}-{:016x}", hasher.finish());
        let kvantum = Path::new("Kvantum");
        files.push((kvantum.join(format!("{name}.kvconfig")), config.into()));
        files.push((kvantum.join(format!("{name}.svg")), picture.into()));
        Ok(Self {
            prefix: prefix.to_owned(),
            name,
            files,
        })
    }

    /// What `gtk-theme-name` and Kvantum's `theme` are set to.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Writes the folder in `themes`, unless it is there, and removes the
    /// earlier ones with the same prefix. It appears with everything in it.
    ///
    /// # Errors
    ///
    /// When a file or a folder cannot be written.
    pub fn write(&self, themes: &Path) -> io::Result<()> {
        let folder = themes.join(&self.name);
        if !folder.is_dir() {
            let partial = themes.join(format!(".{}.{}", self.name, std::process::id()));
            for (path, contents) in &self.files {
                let path = partial.join(path);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(path, contents)?;
            }
            fs::rename(&partial, &folder)?;
        }
        for entry in fs::read_dir(themes)? {
            let entry = entry?;
            if self.is_earlier(&entry.file_name()) {
                fs::remove_dir_all(entry.path())?;
            }
        }
        Ok(())
    }

    /// Whether `name` is one this type gave another folder.
    fn is_earlier(&self, name: &OsStr) -> bool {
        let hash = name
            .to_str()
            .and_then(|name| name.strip_prefix(&self.prefix)?.strip_prefix('-'));
        name != self.name.as_str()
            && hash.is_some_and(|hash| {
                hash.len() == 16 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
    }

    fn shipped(scheme: Scheme, version: GtkVersion, data_dirs: &[PathBuf]) -> Option<PathBuf> {
        let name = match scheme {
            Scheme::Dark => "adw-gtk3-dark",
            Scheme::Light => "adw-gtk3",
        };
        let folder = |dir: &PathBuf| dir.join("themes").join(name).join(version.folder());
        let mut found = data_dirs.iter().map(folder);
        found.find(|folder| folder.join("gtk.css").is_file())
    }

    /// Reads all that is in `from`, but for a second copy of the style sheet
    /// and a preview, as files under `to`.
    fn collect(from: &Path, to: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) -> io::Result<()> {
        let mut paths = fs::read_dir(from)?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<io::Result<Vec<_>>>()?;
        paths.sort();
        for path in paths {
            let Some(name) = path.file_name() else {
                continue;
            };
            if path.is_dir() {
                Self::collect(&path, &to.join(name), files)?;
            } else if name != "gtk-dark.css" && name != "thumbnail.png" {
                files.push((to.join(name), fs::read(&path)?));
            }
        }
        Ok(())
    }
}
