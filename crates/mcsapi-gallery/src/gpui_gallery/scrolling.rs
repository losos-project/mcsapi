//! The Scroll Area specimen.

use gpui::{
    Context, Div, ParentElement, Styled, UniformListScrollHandle, Window, div, px, uniform_list,
};
use mcsapi_components_gpui::{Badge, BadgeVariant, Measure, ScrollArea, ScrollBar, Tokens};

use super::{GalleryView, any, row, rows};

/// How many lines or tags each example scrolls through.
#[derive(Clone, Copy)]
enum Amount {
    Tags = 24,
    Lines = 40,
    Listed = 1000,
}

impl Amount {
    fn names(self, what: &'static str) -> impl Iterator<Item = String> {
        (1..=self as usize).map(move |number| format!("{what} {number}"))
    }
}

/// A bordered box for an example to scroll in.
fn frame(t: &Tokens) -> Div {
    div()
        .flex()
        .flex_col()
        .w(px(280.0))
        .p(Measure::space(8.0))
        .border_1()
        .border_color(t.border)
        .rounded(t.card_radius())
}

pub(super) fn scroll_area(
    _: &mut GalleryView,
    t: &Tokens,
    window: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    let listed = window
        .use_keyed_state("scroll-listed", cx, |_, _| UniformListScrollHandle::new())
        .read(cx)
        .clone();
    let down = ScrollArea::down("scroll-down").children(Amount::Lines.names("Line"));
    let tags = Amount::Tags
        .names("Tag")
        .map(|tag| Badge::new(tag).variant(BadgeVariant::Outline));
    let across = ScrollArea::across("scroll-across")
        .gap(Measure::space(6.0))
        .pb(Measure::space(12.0))
        .children(tags);
    let wide = div()
        .flex_none()
        .min_w(px(560.0))
        .children(Amount::Lines.names("A line wider than its box, so it moves sideways too:"));
    let both = ScrollArea::both("scroll-both").child(wide);
    let list = uniform_list("scroll-list", Amount::Listed as usize, |range, _, _| {
        range
            .map(|row| div().child(format!("Row {}", row + 1)))
            .collect()
    })
    .track_scroll(&listed)
    .size_full();
    rows([
        row(
            t,
            "Down",
            [any(frame(t).h(Measure::control(140.0)).child(down))],
        ),
        row(t, "Across", [any(frame(t).child(across))]),
        row(
            t,
            "Both ways",
            [any(frame(t).h(Measure::control(140.0)).child(both))],
        ),
        row(
            t,
            "Bar for a list",
            [any(frame(t)
                .relative()
                .h(Measure::control(140.0))
                .child(list)
                .child(ScrollBar::new("scroll-list-bar", &listed)))],
        ),
    ])
}
