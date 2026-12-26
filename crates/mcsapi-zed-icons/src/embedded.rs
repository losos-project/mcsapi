//! The SVGs this crate ships, which `build.rs` lists.

include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

/// The SVG at `path` (such as `icons/check.svg`, the form [`IconName::path`](crate::IconName::path)
/// returns), if this crate ships it.
#[must_use]
pub fn embedded_svg(path: &str) -> Option<&'static [u8]> {
    let index = EMBEDDED
        .binary_search_by(|(name, _)| (*name).cmp(path))
        .ok()?;
    EMBEDDED.get(index).map(|(_, bytes)| *bytes)
}

/// The paths of the shipped SVGs that start with `prefix`, sorted.
pub fn embedded_svg_paths(prefix: &str) -> impl Iterator<Item = &'static str> + use<'_> {
    EMBEDDED
        .iter()
        .map(|(name, _)| *name)
        .filter(move |name| name.starts_with(prefix))
}
