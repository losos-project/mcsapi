use std::path::{Path, PathBuf};

use mcsapi_theme::Color;
use x2mcsapi::{GtkVersion, Style, Theme, ThemeFolder};

/// A folder of a test, gone at its end.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("x2mcsapi-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn file(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn names(&self) -> Vec<String> {
        let entries = std::fs::read_dir(&self.0).unwrap();
        let mut names: Vec<_> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn kvantum_draws_every_element_it_names() {
    let svg = x2mcsapi::kvantum_svg(&Style::default());
    let config = x2mcsapi::kvantum_config(&Style::default());
    let parts = ["", "-top", "-bottom", "-left", "-right", "-topleft"];
    let mut framed = 0;
    for section in config
        .split("\n\n")
        .filter(|text| text.contains("frame=true"))
    {
        let element = section
            .lines()
            .find_map(|line| line.strip_prefix("frame.element="))
            .unwrap();
        let state = if element == "focus" { "" } else { "-normal" };
        for part in parts {
            let id = format!("id=\"{element}{state}{part}\"");
            assert!(svg.contains(&id), "{id}");
        }
        framed += 1;
    }
    assert!(framed > 10);
}

#[test]
fn kvantum_ids_are_unique() {
    let svg = x2mcsapi::kvantum_svg(&Style::default());
    let mut ids: Vec<&str> = svg
        .split("id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all);
}

#[test]
fn a_theme_change_reaches_kvantum_and_libadwaita() {
    let style = Style::from_spec(&Theme {
        radius: 9,
        ..Theme::light().with_accent(Color::rgb(0x12, 0x74, 0x56))
    });
    let config = x2mcsapi::kvantum_config(&style);
    assert!(config.contains("link.color=#127456\n"));
    assert!(config.contains("frame.element=button\n"));
    assert!(config.contains("frame.top=9\n"));
    assert!(x2mcsapi::kvantum_svg(&style).contains("#127456"));
    let css = x2mcsapi::libadwaita_css(&[style, Style::default()]);
    assert!(css.contains("@media (prefers-color-scheme: light)"));
    assert!(css.contains("@media (prefers-color-scheme: dark)"));
    assert!(css.contains("--accent-bg-color: rgba(18, 116, 86, 1);"));
}

#[test]
fn a_folder_without_a_shipped_theme_builds_on_gtk_itself() {
    let themes = Scratch::new("built-in");
    let folder = ThemeFolder::new(&Style::default(), "test", &[]).unwrap();
    folder.write(&themes.0).unwrap();
    for version in GtkVersion::ALL {
        let path = Path::new(folder.name()).join(version.folder());
        let css = std::fs::read_to_string(themes.0.join(&path).join("gtk.css")).unwrap();
        assert!(css.starts_with("@import url(\"resource:///org/gtk/libgtk/"));
        assert!(themes.0.join(&path).join("gtk-dark.css").is_file());
    }
    let kvantum = themes.0.join(folder.name()).join("Kvantum");
    for extension in ["kvconfig", "svg"] {
        let file = format!("{}.{extension}", folder.name());
        assert!(kvantum.join(file).is_file());
    }
}

#[test]
fn a_folder_has_the_shipped_theme_in_it() {
    let (data, themes) = (Scratch::new("data"), Scratch::new("copy"));
    data.file("themes/adw-gtk3-dark/gtk-3.0/gtk.css", "/* base */");
    data.file("themes/adw-gtk3-dark/gtk-3.0/gtk-dark.css", "/* base */");
    data.file("themes/adw-gtk3-dark/gtk-3.0/assets/check.svg", "<svg/>");
    let dirs = [PathBuf::from("/nowhere"), data.0.clone()];
    let folder = ThemeFolder::new(&Style::default(), "test", &dirs).unwrap();
    folder.write(&themes.0).unwrap();
    let gtk = themes.0.join(folder.name()).join("gtk-3.0");
    assert!(gtk.join("base/gtk.css").is_file());
    assert!(gtk.join("base/assets/check.svg").is_file());
    assert!(!gtk.join("base/gtk-dark.css").exists());
    let css = std::fs::read_to_string(gtk.join("gtk.css")).unwrap();
    assert!(css.starts_with("@import url(\"base/gtk.css\");"));
}

#[test]
fn a_new_folder_takes_the_place_of_its_own_earlier_one_only() {
    let themes = Scratch::new("earlier");
    themes.file("test-mine/index.theme", "");
    themes.file("other-0123456789abcdef/index.theme", "");
    let dark = ThemeFolder::new(&Style::default(), "test", &[]).unwrap();
    let light = Style::from_spec(&Theme::light());
    let light = ThemeFolder::new(&light, "test", &[]).unwrap();
    assert_ne!(dark.name(), light.name());
    dark.write(&themes.0).unwrap();
    dark.write(&themes.0).unwrap();
    light.write(&themes.0).unwrap();
    let mut left = vec![light.name(), "other-0123456789abcdef", "test-mine"];
    left.sort_unstable();
    assert_eq!(themes.names(), left);
}
