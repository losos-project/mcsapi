//! Themes found on disk.

use std::fs;

use mcsapi_theme::{Library, LoadError, Theme};

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("mcsapi-theme-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn libraries_shadow_in_order_and_follow_inheritance() {
    let (user, system) = (scratch("user"), scratch("system"));
    fs::write(
        system.join("ocean.theme"),
        "name = \"Ocean\"\n[colors]\naccent = \"sky\"\n",
    )
    .unwrap();
    fs::write(
        user.join("ocean.theme"),
        "name = \"My Ocean\"\ninherits = \"base\"\n",
    )
    .unwrap();
    fs::write(
        system.join("base.theme"),
        "[shape]\nradius = 2\n[x]\ny = 1\n",
    )
    .unwrap();
    // A file may extend the built-in theme it replaces.
    fs::write(
        user.join("derisk-dark.theme"),
        "inherits = \"derisk-dark\"\n[shape]\nradius = 9\n",
    )
    .unwrap();
    fs::write(user.join("loop.theme"), "inherits = \"loop2\"\n").unwrap();
    fs::write(user.join("loop2.theme"), "inherits = \"loop\"\n").unwrap();
    let library = Library::new([user.clone(), system.clone()]);

    let ocean = library.load("ocean").unwrap();
    assert_eq!(ocean.theme.name, "My Ocean");
    assert_eq!(ocean.theme.radius, 2);
    // The warning from the inherited file is kept.
    assert_eq!(ocean.warnings.len(), 1);

    assert_eq!(library.load("derisk-dark").unwrap().theme.radius, 9);
    assert_eq!(library.load("derisk-light").unwrap().theme, Theme::light());
    assert!(matches!(library.load("loop"), Err(LoadError::Cycle(_))));
    assert!(matches!(
        library.load("missing"),
        Err(LoadError::NotFound(_))
    ));
    assert!(matches!(
        library.load("../etc/passwd"),
        Err(LoadError::NotFound(_))
    ));

    let ids = library.ids();
    for id in [
        "base",
        "derisk-dark",
        "derisk-high-contrast",
        "derisk-light",
        "ocean",
    ] {
        assert!(ids.iter().any(|known| known == id), "{id} in {ids:?}");
    }
    assert_eq!(ids.iter().filter(|id| *id == "derisk-dark").count(), 1);
    let _ = fs::remove_dir_all(user);
    let _ = fs::remove_dir_all(system);
}
