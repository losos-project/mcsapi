//! Restyles apps that are not built on `mcsapi-ui` so they look coherent with
//! an mcsapi desktop such as derisk.
//!
//! Every output is generated from one [`Style`], which is read from the
//! desktop's theme rather than designed separately: colors and radii from its
//! [`Tokens`], fonts from [`Theme`], and control sizes from
//! `mcsapi_ui::controls`, which `mcsapi-components-gpui` lays out with.
//! Changing the theme changes every foreign app with it. Each target is plain text the
//! foreign toolkit already understands:
//!
//! | Target | Function | How it is applied |
//! | --- | --- | --- |
//! | Electron and Chromium apps | [`electron::spawn`] | Injected into every window and webview over the DevTools protocol |
//! | Web pages, webviews | [`inject_script`] | Evaluated in the page (preload, `executeJavaScript`, DevTools) |
//! | Browser userscript managers | [`userscript`] | Installed in Violentmonkey, Tampermonkey, Greasemonkey |
//! | Any CSS host | [`web_css`] | Linked or injected as a stylesheet |
//! | GTK 3 and GTK 4 | [`gtk_css`], [`gtk4_css`] | Theme directory selected with `GTK_THEME` |
//! | Qt Widgets | [`qt_stylesheet`] | `-stylesheet` argument or `QApplication::setStyleSheet` |
//!
//! ```
//! use x2mcsapi::{Style, inject_script};
//!
//! let script = inject_script(&Style::default());
//! assert!(script.contains("x2mcsapi"));
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod electron;
mod gtk;
mod qt;
mod script;
mod style;
mod web;

pub use gtk::{gtk_css, gtk4_css};
pub use mcsapi_theme::{Theme, Tokens};
pub use qt::qt_stylesheet;
pub use script::{inject_script, userscript};
pub use style::{Fonts, Geometry, Palette, Rgba, Style};
pub use web::web_css;

fn font_list(families: &[String]) -> String {
    let generic = ["serif", "sans-serif", "monospace", "system-ui"];
    families
        .iter()
        .map(|family| {
            if generic.contains(&family.as_str()) {
                family.clone()
            } else {
                format!("\"{}\"", family.replace(['"', '\\'], ""))
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Every target, with the file path it is installed at under the output
/// directory used by [`install`].
///
/// Under an XDG data directory such as `~/.local/share`, `GTK_THEME=x2mcsapi`
/// selects the generated GTK theme.
#[must_use]
pub fn targets(style: &Style) -> [(&'static str, String); 6] {
    [
        ("web/x2mcsapi.css", web_css(style)),
        ("web/x2mcsapi.js", inject_script(style)),
        ("web/x2mcsapi.user.js", userscript(style)),
        ("themes/x2mcsapi/gtk-3.0/gtk.css", gtk_css(style)),
        ("themes/x2mcsapi/gtk-4.0/gtk.css", gtk4_css(style)),
        ("qt/x2mcsapi.qss", qt_stylesheet(style)),
    ]
}

/// Writes every target from [`targets`] under `dir`, creating directories.
///
/// # Errors
///
/// When a directory or a file cannot be written.
pub fn install(style: &Style, dir: &std::path::Path) -> std::io::Result<Vec<std::path::PathBuf>> {
    let mut written = Vec::new();
    for (relative, contents) in targets(style) {
        let path = dir.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, contents)?;
        written.push(path);
    }
    Ok(written)
}
