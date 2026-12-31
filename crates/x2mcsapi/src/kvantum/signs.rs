//! Arrows, marks, handles and separators.

use std::fmt::Write as _;

use super::frame::Frame;
use crate::{Rgba, Style};

/// The shapes that signs are drawn with, on a square of 16.
struct Shape;

impl Shape {
    const DOWN: &str = "M3.5,5.5 L8,10 L12.5,5.5 L13.6,6.6 L8,12.2 L2.4,6.6 Z";
    const UP: &str = "M3.5,10.5 L8,6 L12.5,10.5 L13.6,9.4 L8,3.8 L2.4,9.4 Z";
    const LEFT: &str = "M10.5,3.5 L6,8 L10.5,12.5 L9.4,13.6 L3.8,8 L9.4,2.4 Z";
    const RIGHT: &str = "M5.5,3.5 L10,8 L5.5,12.5 L6.6,13.6 L12.2,8 L6.6,2.4 Z";
    const TICK: &str = "M3.6,8.1 L4.7,7 L6.9,9.2 L11.3,4.6 L12.4,5.7 L6.9,11.4 Z";
    const CROSS: &str = "M4.1,3 L8,6.9 L11.9,3 L13,4.1 L9.1,8 L13,11.9 L11.9,13 L8,9.1 \
                         L4.1,13 L3,11.9 L6.9,8 L3,4.1 Z";
    const MINUS: &str = "M3,7.25 H13 V8.75 H3 Z";
    const PLUS: &str = "M3,7.25 H7.25 V3 H8.75 V7.25 H13 V8.75 H8.75 V13 H7.25 V8.75 H3 Z";
    const BOX: &str = "M3,3 H13 V13 H3 Z M4.5,4.5 V11.5 H11.5 V4.5 Z";
    const DASH: &str = "M4.5,7 H11.5 V9 H4.5 Z";
    const GRIP: &str = "M13,3 L14,4 L4,14 L3,13 Z M13,9 L14,10 L10,14 L9,13 Z";
    /// Keeps a sign's place inside its square.
    const SQUARE: &str = "M0,0 H16 V16 H0 Z";
}

impl Style {
    pub(super) fn kv_signs(&self, svg: &mut String) {
        self.kv_arrows(svg);
        self.kv_marks(svg);
        self.kv_handles(svg);
    }

    fn kv_sign(svg: &mut String, id: &str, shape: &str, colour: Rgba) {
        let place = Frame::paint(None);
        let paint = Frame::paint(Some(colour));
        let _ = writeln!(
            svg,
            "<g id=\"{id}\"><path d=\"{square}\" {place}/>\
             <path d=\"{shape}\" fill-rule=\"evenodd\" {paint}/></g>",
            square = Shape::SQUARE,
        );
    }

    fn kv_arrows(&self, svg: &mut String) {
        let p = self.palette();
        let faint = p.foreground.with_alpha(0x60);
        let states = [
            ("normal", p.muted_foreground),
            ("focused", p.foreground),
            ("pressed", p.foreground),
            ("toggled", p.foreground),
            ("disabled", faint),
        ];
        let signs = [
            ("arrow-down", Shape::DOWN),
            ("arrow-up", Shape::UP),
            ("arrow-left", Shape::LEFT),
            ("arrow-right", Shape::RIGHT),
            ("spin-down", Shape::DOWN),
            ("spin-up", Shape::UP),
            ("tree-minus", Shape::DOWN),
            ("tree-plus", Shape::RIGHT),
            ("tab-close", Shape::CROSS),
            ("mdi-close", Shape::CROSS),
            ("mdi-minimize", Shape::MINUS),
            ("mdi-maximize", Shape::PLUS),
            ("mdi-restore", Shape::BOX),
            ("mdi-shade", Shape::UP),
            ("mdi-menu", Shape::DOWN),
        ];
        for (name, shape) in signs {
            for (state, colour) in states {
                Self::kv_sign(svg, &format!("{name}-{state}"), shape, colour);
            }
        }
    }

    /// Check boxes and radio buttons. Those of menus are marks alone.
    fn kv_marks(&self, svg: &mut String) {
        let p = self.palette();
        let lines = [("normal", p.muted_foreground), ("focused", p.ring)];
        for (state, line) in lines {
            for (name, corner) in [("checkbox", 4.0), ("radio", 7.5)] {
                let shape = |inset: f32, colour| {
                    let (side, corner) = (16.0 - 2.0 * inset, (corner - inset).max(0.0));
                    let paint = Frame::paint(Some(colour));
                    format!(
                        "<rect x=\"{inset}\" y=\"{inset}\" width=\"{side}\" height=\"{side}\" \
                         rx=\"{corner}\" ry=\"{corner}\" {paint}/>"
                    )
                };
                let empty = shape(0.5, line) + &shape(1.5, p.field);
                let _ = writeln!(svg, "<g id=\"{name}-{state}\">{empty}</g>");
                let full = shape(0.5, p.primary);
                let mark = |shape| {
                    let paint = Frame::paint(Some(p.primary_foreground));
                    format!("<path d=\"{shape}\" {paint}/>")
                };
                let checked = if name == "radio" {
                    full.clone() + &shape(5.0, p.primary_foreground)
                } else {
                    full.clone() + &mark(Shape::TICK)
                };
                let _ = writeln!(svg, "<g id=\"{name}-checked-{state}\">{checked}</g>");
                let part = full + &mark(Shape::DASH);
                let _ = writeln!(svg, "<g id=\"{name}-tristate-{state}\">{part}</g>");
            }
        }
    }

    fn kv_handles(&self, svg: &mut String) {
        let p = self.palette();
        let mut discs = |id: &str, size: f32, colour| {
            let (radius, paint) = (size / 2.0, Frame::paint(Some(colour)));
            let _ = writeln!(
                svg,
                "<circle id=\"{id}\" cx=\"{radius}\" cy=\"{radius}\" r=\"{radius}\" {paint}/>"
            );
        };
        for state in ["normal", "disabled"] {
            discs(&format!("slidercursor-{state}"), 16.0, p.primary);
        }
        for state in ["focused", "pressed"] {
            discs(&format!("slidercursor-{state}"), 16.0, p.foreground);
        }
        discs("dial", 48.0, p.secondary);
        discs("dial-handle", 8.0, p.primary);
        let lines = [
            ("menuitem-separator", [32.0, 9.0], true, p.border),
            ("toolbar-separator", [9.0, 32.0], false, p.border),
            ("toolbar-handle", [16.0, 16.0], false, p.border),
            ("header-separator", [4.0, 32.0], false, p.border),
            ("slider-tick-normal", [1.0, 4.0], false, p.muted_foreground),
            ("splitter-grip-normal", [6.0, 32.0], false, p.border),
            ("splitter-grip-focused", [6.0, 32.0], false, p.ring),
            ("splitter-grip-pressed", [6.0, 32.0], false, p.ring),
        ];
        for (id, size, is_flat, colour) in lines {
            Self::kv_line(svg, id, size, is_flat, colour);
        }
        Self::kv_sign(svg, "resize-grip-normal", Shape::GRIP, p.muted_foreground);
        for id in ["button-default-indicator", "flat-button-default-indicator"] {
            let place = Frame::paint(None);
            let _ = writeln!(svg, "<path id=\"{id}\" d=\"{}\" {place}/>", Shape::SQUARE);
        }
    }

    /// A thin line through the middle of the place a separator takes.
    fn kv_line(svg: &mut String, id: &str, size: [f32; 2], is_flat: bool, colour: Rgba) {
        let [width, height] = size;
        let (place, paint) = (Frame::paint(None), Frame::paint(Some(colour)));
        let line = if is_flat {
            [0.0, (height - 1.0) / 2.0, width, 1.0]
        } else {
            [(width - 1.0) / 2.0, 0.0, 1.0, height]
        };
        let [x, y, line_width, line_height] = line;
        let _ = writeln!(
            svg,
            "<g id=\"{id}\"><rect width=\"{width}\" height=\"{height}\" {place}/>\
             <rect x=\"{x}\" y=\"{y}\" width=\"{line_width}\" height=\"{line_height}\" {paint}/></g>"
        );
    }
}
