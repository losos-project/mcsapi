//! Sections that open and close.

use gpui::{Context, Div, ParentElement, Styled, Window, div, px};
use mcsapi_components_gpui::{Collapsible, Tokens};

use super::GalleryView;

pub(super) fn collapsible(
    _: &mut GalleryView,
    _: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    div()
        .w(px(420.0))
        .flex()
        .flex_col()
        .child(
            Collapsible::new("starred", "@peduarte starred 3 repositories")
                .default_open(true)
                .children([
                    "@radix-ui/primitives",
                    "@radix-ui/colors",
                    "@stitches/react",
                ]),
        )
        .child(
            Collapsible::new("closed", "Starts closed")
                .detail("1 line")
                .child("Hidden until opened."),
        )
}

pub(super) fn accordion(
    _: &mut GalleryView,
    _: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    div()
        .w(px(420.0))
        .flex()
        .flex_col()
        .child(Collapsible::new("accessible", "Is it accessible?").divided().child(
            "Yes. Tab reaches the headers, and Enter, Space and the arrow keys work on them.",
        ))
        .child(
            Collapsible::new("styled", "Is it styled?").divided()
                .child("Yes. It reads its colors from the shell theme."),
        )
        .child(Collapsible::new("animated", "Is it animated?").divided().child("The arrow turns as it opens."))
}
