//! That the icon names and the shipped SVGs agree.

use std::path::PathBuf;

use strum::{IntoEnumIterator as _, ParseError};

use crate::IconName;

#[test]
fn test_all_icons_exist() {
    let asset_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    for icon in IconName::iter() {
        let icon_path = asset_path.join(&*icon.path());
        assert!(
            icon_path.exists(),
            "Icon {icon:?} does not exist at {icon_path:?}",
        );
    }
}

#[test]
fn test_no_dangling_icons() -> Result<(), ParseError> {
    let icons_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("icons");

    for entry in std::fs::read_dir(&icons_dir).expect("failed to read icons directory") {
        let path = entry.expect("failed to read icons directory entry").path();
        if path.extension().is_none_or(|extension| extension != "svg") {
            continue;
        }
        let file_stem = path
            .file_stem()
            .and_then(|file_stem| file_stem.to_str())
            .expect("icon file name is not valid UTF-8");

        file_stem.parse::<IconName>()?;
    }

    Ok(())
}

#[test]
fn every_icon_is_embedded() {
    for icon in IconName::iter() {
        assert!(
            crate::embedded_svg(&icon.path()).is_some(),
            "{icon:?} is not embedded"
        );
    }
    assert!(crate::embedded_svg("icons/no_such_icon.svg").is_none());
}
