//! The text styles.

use gpui::{Context, Div, Window};
use mcsapi_components_gpui::{Tokens, blockquote, typography};

use super::{GalleryView, any, row, rows};

pub(super) fn type_scale(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(t, "h1", [any(typography::h1(t, "Taxing Laughter"))]),
        row(
            t,
            "h2",
            [any(typography::h2(t, "The People of the Kingdom"))],
        ),
        row(t, "h3", [any(typography::h3(t, "The Joke Tax"))]),
        row(
            t,
            "h4",
            [any(typography::h4(t, "People stopped telling jokes"))],
        ),
        row(
            t,
            "p",
            [any(typography::p(
                t,
                "The king thought long and hard, and finally came up with a brilliant plan.",
            ))],
        ),
        row(
            t,
            "lead",
            [any(typography::lead(
                t,
                "A modal dialog that interrupts the user.",
            ))],
        ),
        row(
            t,
            "large",
            [any(typography::large(t, "Are you absolutely sure?"))],
        ),
        row(t, "small", [any(typography::small(t, "Email address"))]),
        row(
            t,
            "muted",
            [any(typography::muted(t, "Enter your email address."))],
        ),
        row(
            t,
            "inline_code",
            [any(typography::inline_code(
                t,
                "cargo run -p mcsapi-gallery --features gpui",
            ))],
        ),
        row(
            t,
            "blockquote",
            [any(blockquote(
                t,
                typography::blockquote(
                    t,
                    "\"After all,\" he said, \"everyone enjoys a good joke.\"",
                ),
            ))],
        ),
    ])
}
