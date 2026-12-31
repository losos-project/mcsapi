//! The nine parts of a panel: four corners, four sides and the middle.

use std::fmt::Write as _;

use crate::Rgba;

/// A corner of a frame.
#[derive(Clone, Copy, Debug)]
struct Corner {
    name: &'static str,
    is_right: bool,
    is_bottom: bool,
}

impl Corner {
    const ALL: [Self; 4] = [
        Self::new("topleft", false, false),
        Self::new("topright", true, false),
        Self::new("bottomleft", false, true),
        Self::new("bottomright", true, true),
    ];

    const fn new(name: &'static str, is_right: bool, is_bottom: bool) -> Self {
        Self {
            name,
            is_right,
            is_bottom,
        }
    }
}

/// How a panel looks: its fill, the line around it, and the sizes of both.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    pub(super) fill: Option<Rgba>,
    pub(super) line: Option<Rgba>,
    /// How wide the frame is, which is also its corners' radius.
    pub(super) size: f32,
    /// How wide the line is.
    pub(super) width: f32,
}

impl Frame {
    /// Writes the panel's parts, named after `element`.
    pub(super) fn write(&self, element: &str, svg: &mut String) {
        let middle = Self::rect([0.0, 0.0, 32.0, 32.0], self.fill);
        let _ = writeln!(svg, "<g id=\"{element}\">{middle}</g>");
        for corner in Corner::ALL {
            let parts = self.corner(corner);
            let _ = writeln!(svg, "<g id=\"{element}-{}\">{parts}</g>", corner.name);
        }
        let (size, line) = (self.size, self.line_width());
        let inner = size - line;
        let sides = [
            ("top", [0.0, 0.0, 32.0, line], [0.0, line, 32.0, inner]),
            ("bottom", [0.0, inner, 32.0, line], [0.0, 0.0, 32.0, inner]),
            ("left", [0.0, 0.0, line, 32.0], [line, 0.0, inner, 32.0]),
            ("right", [inner, 0.0, line, 32.0], [0.0, 0.0, inner, 32.0]),
        ];
        for (name, outer, rest) in sides {
            let parts = Self::rect(outer, self.line) + &Self::rect(rest, self.fill);
            let _ = writeln!(svg, "<g id=\"{element}-{name}\">{parts}</g>");
        }
    }

    fn line_width(&self) -> f32 {
        self.line.map_or(0.0, |_| self.width.min(self.size))
    }

    /// A quarter of a disc in the fill inside a quarter of a ring in the
    /// line's colour. They do not overlap, as either can be translucent.
    fn corner(&self, corner: Corner) -> String {
        let (size, line) = (self.size, self.line_width());
        let radius = size - line;
        // Drawn as the top left corner, and mirrored into the others.
        let at = |x: f32, y: f32| {
            let x = if corner.is_right { size - x } else { x };
            let y = if corner.is_bottom { size - y } else { y };
            format!("{x},{y}")
        };
        let is_mirrored = corner.is_right != corner.is_bottom;
        let (there, back) = (u8::from(!is_mirrored), u8::from(is_mirrored));
        let inner = format!(
            "M{} A{radius} {radius} 0 0 {there} {} L{} Z",
            at(line, size),
            at(size, line),
            at(size, size),
        );
        let mut parts = Self::path(&inner, self.fill);
        if line > 0.0 {
            let ring = format!(
                "M{} A{size} {size} 0 0 {there} {} L{} A{radius} {radius} 0 0 {back} {} Z",
                at(0.0, size),
                at(size, 0.0),
                at(size, line),
                at(line, size),
            );
            parts += &Self::path(&ring, self.line);
        }
        parts
    }

    /// A shape in `colour`, or one that is there and cannot be seen: Kvantum
    /// draws its own default for an element that is missing.
    fn path(shape: &str, colour: Option<Rgba>) -> String {
        format!("<path d=\"{shape}\" {}/>", Self::paint(colour))
    }

    fn rect([x, y, width, height]: [f32; 4], colour: Option<Rgba>) -> String {
        if width <= 0.0 || height <= 0.0 {
            return String::new();
        }
        let paint = Self::paint(colour);
        format!("<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" {paint}/>")
    }

    /// The attributes that paint a shape in `colour`.
    pub(super) fn paint(colour: Option<Rgba>) -> String {
        let Some(colour) = colour else {
            return "fill=\"#000000\" fill-opacity=\"0\"".to_owned();
        };
        let opacity = f32::from(colour.a) / 255.0;
        let solid = colour.with_alpha(255);
        format!("fill=\"{solid}\" fill-opacity=\"{opacity}\"")
    }
}
