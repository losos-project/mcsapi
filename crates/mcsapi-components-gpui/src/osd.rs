//! On-screen displays: what a key just did, over everything for a moment.

use std::{rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Global, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Window, deferred, div, prelude::*, px,
};

use crate::{Measure, Progress, Tokens};

/// What a key just did, in one line: the volume and how loud it is, or the
/// keyboard layout typed in now.
///
/// It is only the card. An app shows it with [`OsdHost`]; a shell that paints
/// over the desktop itself puts it where it likes.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Osd {
    text: SharedString,
    icon: Option<AnyElement>,
    level: Option<f32>,
}

impl Osd {
    /// How long one stays, after the last key that changed it.
    pub const STAYS: Duration = Duration::from_millis(1500);

    /// A display that says `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            level: None,
        }
    }

    /// Puts `icon` before the text.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Adds a bar that is `level` full, from 0 to 1, and the percentage.
    pub fn level(mut self, level: f32) -> Self {
        self.level = Some(level.clamp(0.0, 1.0));
        self
    }

    /// What a screen reader says.
    fn said(&self) -> SharedString {
        match self.percent() {
            Some(percent) => format!("{}, {percent}", self.text).into(),
            None => self.text.clone(),
        }
    }

    fn percent(&self) -> Option<String> {
        self.level.map(|level| format!("{:.0}%", level * 100.0))
    }
}

impl RenderOnce for Osd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let percent = self.percent().map(|percent| {
            div()
                .flex_none()
                .w(px(40.0))
                .flex()
                .justify_end()
                .child(percent)
        });
        div()
            .id("osd")
            .role(Role::Status)
            .aria_label(self.said())
            .flex_none()
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .px(Measure::space(18.0))
            .py(Measure::space(12.0))
            .bg(t.card)
            .border_1()
            .border_color(t.border)
            .rounded(t.card_radius())
            .text_size(Measure::text(15.0))
            .text_color(t.foreground)
            .whitespace_nowrap()
            .children(self.icon)
            .child(self.text)
            .children(self.level.map(|level| Progress::new(level).width(160.0)))
            .children(percent)
    }
}

/// Draws the [`Osd`] shown last, in the lower middle of the window, until its
/// time is up. Add one to the root of the window.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct OsdHost;

type Draw = Rc<dyn Fn(&mut App) -> Osd>;

/// The display up now, and how many there have been.
#[derive(Default)]
struct Current {
    draw: Option<Draw>,
    turn: u64,
}

impl Global for Current {}

impl OsdHost {
    /// Shows what `draw` makes, in place of any display still up.
    pub fn show(cx: &mut App, draw: impl Fn(&mut App) -> Osd + 'static) {
        let current = cx.default_global::<Current>();
        current.draw = Some(Rc::new(draw));
        current.turn += 1;
        let turn = current.turn;
        cx.refresh_windows();
        let timer = cx.background_executor().timer(Osd::STAYS);
        cx.spawn(async move |cx| {
            timer.await;
            cx.update(|cx| {
                let current = cx.default_global::<Current>();
                // A later one has its own time.
                if current.turn == turn {
                    current.draw = None;
                    cx.refresh_windows();
                }
            });
        })
        .detach();
    }

    /// Whether one is up.
    #[must_use]
    pub fn is_up(cx: &App) -> bool {
        cx.try_global::<Current>()
            .is_some_and(|current| current.draw.is_some())
    }
}

impl RenderOnce for OsdHost {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let draw = cx.try_global::<Current>().and_then(|c| c.draw.clone());
        let Some(draw) = draw else {
            return div().into_any_element();
        };
        let osd = draw(cx);
        let row = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(96.0))
            .flex()
            .justify_center()
            .child(osd);
        deferred(row).with_priority(30).into_any_element()
    }
}
