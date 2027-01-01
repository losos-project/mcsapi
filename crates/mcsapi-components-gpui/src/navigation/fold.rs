//! Whether something that folds is open, and the arrow that says so.

use std::{f32::consts::FRAC_PI_2, time::Duration};

use gpui::{
    Animation, AnimationExt as _, AnyElement, Bounds, Context, Hsla, IntoElement, ParentElement,
    PathBuilder, Pixels, Point, Styled, canvas, div, ease_out_quint, point, px,
};

/// Open or folded, and how often it was turned over.
pub(super) struct Fold {
    open: bool,
    turns: usize,
}

impl Fold {
    pub(super) fn new(open: bool) -> Self {
        Self { open, turns: 0 }
    }

    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or folds it, where it is not so already.
    pub(super) fn set(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            self.turns += 1;
            cx.notify();
        }
    }

    /// Takes over what the app says, in the frame that is being drawn.
    pub(super) fn follow(&mut self, open: bool) {
        self.turns += usize::from(self.open != open);
        self.open = open;
    }

    /// An arrow that points right while it is folded and down while it is
    /// open. A press turns it; GPUI leaves that out where motion is reduced.
    pub(super) fn arrow(&self, color: Hsla) -> AnyElement {
        let open = self.open;
        let arrow = div().flex_none().size(px(16.0));
        if self.turns == 0 {
            return arrow
                .child(Self::drawn(f32::from(u8::from(open)), color))
                .into_any_element();
        }
        let turn = Animation::new(Duration::from_millis(300)).with_easing(ease_out_quint());
        arrow
            .with_animation(("turn", self.turns), turn, move |arrow, done| {
                arrow.child(Self::drawn(if open { done } else { 1.0 - done }, color))
            })
            .into_any_element()
    }

    /// The arrow, `turn` of the way from right to down.
    fn drawn(turn: f32, color: Hsla) -> impl IntoElement {
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let mut path = PathBuilder::stroke(px(1.5));
                let [first, tip, last] = Self::corners(bounds, turn * FRAC_PI_2);
                path.move_to(first);
                path.line_to(tip);
                path.line_to(last);
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            },
        )
        .size_full()
    }

    /// Where the arrow's two lines start, meet and end, turned by `angle`.
    fn corners(bounds: Bounds<Pixels>, angle: f32) -> [Point<Pixels>; 3] {
        let (sin, cos) = angle.sin_cos();
        let center = bounds.center();
        [(-2.0, -4.0), (2.0, 0.0), (-2.0, 4.0)].map(|(x, y): (f32, f32)| {
            point(
                center.x + px(x * cos - y * sin),
                center.y + px(x * sin + y * cos),
            )
        })
    }
}
