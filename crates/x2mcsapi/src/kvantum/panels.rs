//! Which panels there are, and what they look like in each state.

use super::frame::Frame;
use crate::{Rgba, Style};

/// One element of the picture that is drawn as a panel.
#[derive(Clone, Copy, Debug)]
pub(super) struct Panel {
    element: &'static str,
    state: &'static str,
    frame: Frame,
}

impl Panel {
    pub(super) fn write(&self, svg: &mut String) {
        let element = format!("{}{}", self.element, self.state);
        self.frame.write(&element, svg);
    }

    /// Every panel of a theme in `style`.
    pub(super) fn all(style: &Style) -> Vec<Self> {
        let mut all = style.kv_control_panels();
        all.extend(style.kv_item_panels());
        all.extend(style.kv_surface_panels());
        all
    }
}

impl Style {
    /// A panel of `element` for each state, filled and outlined as given.
    fn kv_panels<const N: usize>(
        &self,
        element: &'static str,
        size: f32,
        states: [(&'static str, Option<Rgba>, Option<Rgba>); N],
    ) -> [Panel; N] {
        let width = self.geometry.border_width;
        states.map(|(state, fill, line)| Panel {
            element,
            state,
            frame: Frame {
                fill,
                line,
                size: size.max(1.0),
                width,
            },
        })
    }

    /// Buttons and fields.
    fn kv_control_panels(&self) -> Vec<Panel> {
        let p = self.palette();
        let radius = self.geometry.control_radius;
        let (line, ring) = (Some(p.border), Some(p.ring));
        let (field, button) = (Some(p.field), Some(p.secondary));
        let (hover, on) = (Some(p.hover), Some(p.selected));
        let mut all = Vec::from(self.kv_panels(
            "button",
            radius,
            [
                ("-normal", button, line),
                ("-focused", hover, line),
                ("-pressed", hover, ring),
                ("-toggled", on, ring),
                // A default button's text has the colour of all the others.
                ("-default", button, ring),
            ],
        ));
        all.extend(self.kv_panels(
            "tool",
            radius,
            [
                ("-normal", None, None),
                ("-focused", hover, None),
                ("-pressed", hover, line),
                ("-toggled", on, None),
            ],
        ));
        let field_states = [
            ("-normal", field, line),
            ("-focused", field, ring),
            ("-pressed", field, ring),
            ("-toggled", field, ring),
        ];
        all.extend(self.kv_panels("lineedit", radius, field_states));
        all.extend(self.kv_panels("combo", radius, field_states));
        all.extend(self.kv_panels("focus", radius, [("", None, ring)]));
        all
    }

    /// What can be chosen: entries of lists and menus, tabs and headers.
    fn kv_item_panels(&self) -> Vec<Panel> {
        let p = self.palette();
        let radius = self.item_radius();
        let (hover, on) = (Some(p.hover), Some(p.selected));
        let mut all = Vec::from(self.kv_panels(
            "itemview",
            radius,
            [
                ("-normal", None, None),
                ("-focused", hover, None),
                ("-pressed", on, None),
                ("-toggled", on, None),
            ],
        ));
        for element in ["menuitem", "menubaritem", "tab"] {
            let toggled = if element == "tab" { on } else { hover };
            all.extend(self.kv_panels(
                element,
                radius,
                [
                    ("-normal", None, None),
                    ("-focused", hover, None),
                    ("-pressed", hover, None),
                    ("-toggled", toggled, None),
                ],
            ));
        }
        all.extend(self.kv_panels(
            "header",
            radius,
            [
                ("-normal", None, None),
                ("-focused", hover, None),
                ("-pressed", hover, None),
                ("-toggled", None, None),
            ],
        ));
        all
    }

    /// What lies on a window, and the tracks of what moves.
    fn kv_surface_panels(&self) -> Vec<Panel> {
        let p = self.palette();
        let g = &self.geometry;
        let (line, card) = (Some(p.border), Some(p.card));
        let bar = p.foreground.with_alpha(0x40);
        let mut all = Vec::new();
        // A list is a plain rectangle inside its frame, so that one is narrow.
        let frames = [
            ("common", Self::KV_FRAME),
            ("groupbox", g.control_radius),
            ("tabframe", g.control_radius),
        ];
        for (element, size) in frames {
            all.extend(self.kv_panels(element, size, [("-normal", None, line)]));
        }
        for (element, size) in [("menu", g.card_radius), ("tooltip", g.control_radius)] {
            all.extend(self.kv_panels(element, size, [("-normal", card, line)]));
        }
        for element in ["window", "menubar", "toolbar", "titlebar"] {
            let page = Some(p.background);
            all.extend(self.kv_panels(element, 1.0, [("-normal", page, None)]));
        }
        let (track, done) = (Some(p.border), Some(p.primary));
        let round = Self::KV_BAR / 2.0;
        all.extend(self.kv_panels("progress", round, [("-normal", track, None)]));
        all.extend(self.kv_panels("progress-pattern", round, [("-normal", done, None)]));
        all.extend(self.kv_panels(
            "slider",
            round,
            [("-normal", track, None), ("-toggled", done, None)],
        ));
        all.extend(self.kv_panels(
            "scrollbarslider",
            Self::KV_SCROLL / 2.0,
            [
                ("-normal", Some(bar), None),
                ("-focused", Some(bar.with_alpha(0x70)), None),
                ("-pressed", Some(bar.with_alpha(0x90)), None),
            ],
        ));
        all
    }
}
