//! [`ScrollArea`], the one way a window moves what does not fit in it.

use gpui::{
    AnyElement, App, Div, ElementId, InteractiveElement, Interactivity, IntoElement, ParentElement,
    Pixels, Point, RenderOnce, ScrollHandle, Stateful, StyleRefinement, Styled, Window, div,
    prelude::*, px,
};

use crate::scroll_bar::{ScrollBar, Way};

/// A column (or a row, [`ScrollArea::across`]) that scrolls what does not
/// fit, with a bar to drag for as long as something does not. Styles go to
/// the column. It fills its flex parent; [`ScrollArea::hug`] makes it as
/// large as its content until there is no more room.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct ScrollArea {
    id: ElementId,
    way: Way,
    column: Stateful<Div>,
    handle: Option<ScrollHandle>,
    hug: bool,
    tallest: Option<f32>,
    outside: f32,
}

impl ScrollArea {
    fn new(id: ElementId, way: Way, column: Div) -> Self {
        Self {
            column: column.id(id.clone()),
            id,
            way,
            handle: None,
            hug: false,
            tallest: None,
            outside: 0.0,
        }
    }

    /// A column that scrolls up and down. `id` must be unique in the
    /// window, and names the position kept between frames.
    pub fn down(id: impl Into<ElementId>) -> Self {
        Self::new(id.into(), Way::Down, div().flex().flex_col())
    }

    /// A row that scrolls sideways, by a plain wheel too.
    pub fn across(id: impl Into<ElementId>) -> Self {
        Self::new(id.into(), Way::Across, div().flex()).hug()
    }

    /// A column that scrolls both ways. Give its child a minimum width:
    /// only what is wider than the area scrolls sideways.
    pub fn both(id: impl Into<ElementId>) -> Self {
        Self::new(id.into(), Way::Both, div().flex().flex_col())
    }

    /// Takes only the room its content needs, and less when there is less.
    pub fn hug(mut self) -> Self {
        self.hug = true;
        self
    }

    /// [`ScrollArea::hug`], scrolling from `height` pixels and never sooner.
    pub fn up_to(mut self, height: f32) -> Self {
        self.tallest = Some(height);
        self.hug()
    }

    /// Draws the bar `distance` pixels outside the area, in the margin
    /// around it, instead of over the content's edge.
    pub fn bar_outside(mut self, distance: f32) -> Self {
        self.outside = distance;
        self
    }

    /// Scrolls through `handle`, for a view that moves it itself. It must
    /// be the same one on every frame.
    pub fn track(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// Where `handle` is, without what the last wheel turn went over by.
    fn place(handle: &ScrollHandle) -> Point<Pixels> {
        let (at, most) = (handle.offset(), handle.max_offset());
        Point::new(
            at.x.clamp(-most.x, Pixels::ZERO),
            at.y.clamp(-most.y, Pixels::ZERO),
        )
    }
}

impl Styled for ScrollArea {
    fn style(&mut self) -> &mut StyleRefinement {
        self.column.style()
    }
}

impl InteractiveElement for ScrollArea {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.column.interactivity()
    }
}

impl StatefulInteractiveElement for ScrollArea {}

impl ParentElement for ScrollArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.column.extend(elements);
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.handle.unwrap_or_else(|| {
            let kept = (self.id.clone(), "scroll-place");
            window
                .use_keyed_state(ElementId::from(kept), cx, |_, _| ScrollHandle::new())
                .read(cx)
                .clone()
        });
        let column = match self.way {
            Way::Down => self.column.overflow_y_scroll(),
            Way::Across => self.column.overflow_x_scroll(),
            Way::Both => self.column.overflow_scroll(),
        };
        let bars = ScrollBar::new(self.id, &handle)
            .along(self.way)
            .outside(self.outside);
        let (before, moved) = (Self::place(&handle), handle.clone());
        let area = div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .when(self.way != Way::Across, Styled::min_h_0)
            .when_some(self.tallest, |area, most| area.flex_none().max_h(px(most)))
            .when(!self.hug, |area| area.flex_1().size_full());
        area.child(
            column
                .track_scroll(&handle)
                .min_w_0()
                .when(self.way != Way::Across, Styled::min_h_0)
                .when(!self.hug, Styled::flex_1),
        )
        .child(bars)
        // An area in another keeps a turn of the wheel it could use, and
        // passes on the one it is at its end for.
        .on_scroll_wheel(move |_, _, cx| {
            if Self::place(&moved) != before {
                cx.stop_propagation();
            }
        })
    }
}
