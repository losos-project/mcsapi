//! The mark at the end of a menu entry: a switch, or the dot of a choice.

use gpui::{Hsla, Role, div, prelude::*};

use crate::prelude::*;

/// What an entry that sets something shows. No entry has a check mark.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryMark {
    /// Turns something on and off.
    Switch(bool),
    /// One of several, of which one is chosen.
    Choice(bool),
}

/// What a mark is drawn with.
#[derive(Clone, Copy, Debug)]
pub struct MarkColors {
    accent: Hsla,
    on_accent: Hsla,
    track: Hsla,
    edge: Hsla,
    knob: Hsla,
}

impl MarkColors {
    /// `on` is the ground and the knob of a switch that is on, and its ground
    /// the dot of a choice; `off` is the ground, the edge and the knob of one
    /// that is off.
    #[must_use]
    pub const fn new(on: (Hsla, Hsla), off: (Hsla, Hsla, Hsla)) -> Self {
        Self {
            accent: on.0,
            on_accent: on.1,
            track: off.0,
            edge: off.1,
            knob: off.2,
        }
    }

    /// The colors of a menu.
    pub(super) fn menu(cx: &App) -> Self {
        let colors = cx.theme().colors();
        Self::new(
            (colors.text_accent, colors.elevated_surface_background),
            (colors.editor_background, colors.border, colors.text_muted),
        )
    }
}

impl EntryMark {
    /// Whether it is on, or the one chosen.
    #[must_use]
    pub const fn is_on(self) -> bool {
        match self {
            Self::Switch(on) | Self::Choice(on) => on,
        }
    }

    /// What screen readers call an entry with it.
    #[must_use]
    pub const fn role(self) -> Role {
        match self {
            Self::Switch(_) => Role::MenuItemCheckBox,
            Self::Choice(_) => Role::MenuItemRadio,
        }
    }

    /// Draws it, 32 pixels wide and 18 high.
    #[must_use]
    pub fn draw(self, colors: &MarkColors) -> Div {
        let room = div()
            .flex_none()
            .w(px(32.0))
            .h(px(18.0))
            .p(px(2.0))
            .flex()
            .items_center();
        match self {
            Self::Switch(on) => {
                let (track, edge, knob) = if on {
                    (colors.accent, colors.accent, colors.on_accent)
                } else {
                    (colors.track, colors.edge, colors.knob)
                };
                room.when(on, Styled::justify_end)
                    .rounded_full()
                    .border_1()
                    .border_color(edge)
                    .bg(track)
                    .child(div().size(px(12.0)).rounded_full().bg(knob))
            }
            Self::Choice(chosen) => room.justify_center().when(chosen, |room| {
                room.child(div().size(px(8.0)).rounded_full().bg(colors.accent))
            }),
        }
    }
}
