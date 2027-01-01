//! That the gallery draws every component.

use std::collections::HashSet;

use super::RENDERERS;
use crate::{find, specimens};

/// Items of mcsapi-components-gpui that no specimen needs to list.
const NOT_SHOWN: &[&str] = &[
    // Every specimen is drawn with the tokens and sizes and every field with
    // these; the theme select and the form specimens exercise them.
    "Tokens",
    "Measure",
    "TextInput",
    "bind_text_input_keys",
    "bind_menu_keys",
    "Handler",
    // The gallery's application serves its icons from `Assets`, and
    // `install_theme` is `Tokens::install` with fonts. `ui` and `theme`
    // re-export Zed's crates, whose components the specimens draw
    // through the wrappers above.
    "Assets",
    "install_theme",
    "ui",
    "theme",
    // Chooses a font for the reader's language and draws nothing itself.
    "HanFonts",
];

#[test]
fn every_specimen_has_one_renderer() {
    let mut rendered = HashSet::new();
    for (name, _) in RENDERERS {
        assert!(find(name).is_some(), "renderer for unknown specimen {name}");
        assert!(rendered.insert(*name), "two renderers for {name}");
    }
    let missing: Vec<&str> = specimens()
        .map(|s| s.name)
        .filter(|name| !rendered.contains(name))
        .collect();
    assert!(
        missing.is_empty(),
        "specimens {missing:?} have no GPUI renderer; add one to RENDERERS in src/gpui_gallery.rs"
    );
}

#[test]
fn every_gpui_component_has_a_specimen() {
    let source = include_str!("../../../mcsapi-components-gpui/src/lib.rs");
    let mut exports: Vec<&str> = source
        .split("pub use ")
        .skip(1)
        .filter_map(|statement| statement.split(';').next())
        .flat_map(|statement| match statement.split_once('{') {
            Some((_, list)) => list.trim_end_matches(['}', ' ', '\n']).split(','),
            None => statement.rsplit("::").next().unwrap_or_default().split(','),
        })
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect();
    exports.push("Handler");
    assert!(exports.contains(&"Button"), "parsed {exports:?}");
    let shown: HashSet<&str> = specimens().flat_map(|s| s.api.iter().copied()).collect();
    let missing: Vec<&str> = exports
        .into_iter()
        .filter(|name| !shown.contains(name) && !NOT_SHOWN.contains(name))
        .collect();
    assert!(
        missing.is_empty(),
        "mcsapi-components-gpui exports {missing:?} but no specimen lists them in `api`"
    );
}
