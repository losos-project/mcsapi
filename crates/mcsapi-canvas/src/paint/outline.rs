//! The points round a shape, and which way is out at each.

use super::Radii;
use crate::{Pos2, Rect, Vec2};

/// Points, each with how far to go to get one further out.
#[derive(Clone, Debug, Default)]
pub(super) struct Outline {
    points: Vec<(Pos2, Vec2)>,
    /// Whether the last is joined to the first.
    pub(super) closed: bool,
}

impl Outline {
    /// Points closer than this are one.
    const NEAR: f32 = 0.001;

    fn apart(points: &mut Vec<Pos2>) {
        points.dedup_by(|a, b| a.distance(*b) < Self::NEAR);
    }

    /// Into how many lines a quarter of a circle is cut.
    fn steps(radius: f32) -> u8 {
        match radius {
            r if r <= 0.0 => 0,
            r if r <= 2.0 => 2,
            r if r <= 5.0 => 4,
            r if r < 18.0 => 8,
            r if r < 50.0 => 16,
            _ => 32,
        }
    }

    /// Round `points`, which go clockwise; if they do not they are turned.
    pub(super) fn round(mut points: Vec<Pos2>) -> Self {
        Self::apart(&mut points);
        if points.len() > 1 && points[0].distance(points[points.len() - 1]) < Self::NEAR {
            points.pop();
        }
        let after = points.iter().skip(1).chain(points.first());
        let twice: f32 = (points.iter().zip(after))
            .map(|(a, b)| a.x * b.y - b.x * a.y)
            .sum();
        if twice < 0.0 {
            points.reverse();
        }
        Self::join(&points, true)
    }

    /// Along `points`, which end somewhere else.
    pub(super) fn along(mut points: Vec<Pos2>) -> Self {
        Self::apart(&mut points);
        Self::join(&points, false)
    }

    /// Where two lines meet, out is between what it is for either, further
    /// the sharper the corner.
    fn join(points: &[Pos2], closed: bool) -> Self {
        let count = points.len();
        if count < 2 {
            return Self::default();
        }
        let side = |i: usize| (points[(i + 1) % count] - points[i % count]).unit().left();
        let at = |i: usize| {
            let (into, from) = match i {
                0 if !closed => (side(0), side(0)),
                i if !closed && i + 1 == count => (side(i - 1), side(i - 1)),
                i => (side(i + count - 1), side(i)),
            };
            let out = (into + from) / 2.0;
            let square = out.x * out.x + out.y * out.y;
            // A line that turns back on itself has no corner to speak of.
            (points[i], out / square.max(0.05))
        };
        Self {
            points: (0..count).map(at).collect(),
            closed,
        }
    }

    /// Round a box.
    pub(super) fn rect(rect: Rect, radii: Radii) -> Self {
        let most = rect.size().min_elem() / 2.0;
        let radii = radii.map(|r| r.clamp(0.0, most.max(0.0)));
        let (min, max) = (rect.min, rect.max);
        let corners = [
            (Pos2::new(max.x - radii.se, max.y - radii.se), radii.se),
            (Pos2::new(min.x + radii.sw, max.y - radii.sw), radii.sw),
            (Pos2::new(min.x + radii.nw, min.y + radii.nw), radii.nw),
            (Pos2::new(max.x - radii.ne, min.y + radii.ne), radii.ne),
        ];
        let corners = corners.into_iter().enumerate();
        Self::round(
            corners
                .flat_map(|(quarter, (center, radius))| Self::arc(center, radius, quarter))
                .collect(),
        )
    }

    /// Round a disc.
    pub(super) fn circle(center: Pos2, radius: f32) -> Self {
        let arcs = (0..4).flat_map(|quarter| Self::arc(center, radius, quarter));
        Self::round(arcs.collect())
    }

    /// A quarter of a circle; the first one goes from the right to the
    /// bottom.
    fn arc(center: Pos2, radius: f32, quarter: usize) -> impl Iterator<Item = Pos2> {
        let steps = Self::steps(radius);
        (0..=steps).map(move |step| {
            // Whole quarters land exactly on the axes.
            let (quarter, step) = if step == steps && steps > 0 {
                (quarter + 1, 0)
            } else {
                (quarter, step)
            };
            let turn = f32::from(step) / f32::from(steps.max(1)) * std::f32::consts::FRAC_PI_2;
            let (down, right) = turn.sin_cos();
            let mut way = Vec2::new(right, down);
            for _ in 0..quarter {
                way = -way.left();
            }
            center + way * radius
        })
    }

    /// How many points there are, as a mesh numbers them.
    pub(super) fn len(&self) -> u32 {
        u32::try_from(self.points.len()).unwrap_or(u32::MAX)
    }

    /// The points, all `by` further out.
    pub(super) fn out(&self, by: f32) -> impl Iterator<Item = Pos2> {
        self.points.iter().map(move |(at, out)| *at + *out * by)
    }

    /// The same, `by` further out.
    pub(super) fn grown(mut self, by: f32) -> Self {
        for (at, out) in &mut self.points {
            *at += *out * by;
        }
        self
    }

    /// Moves the ends `by` further along the line.
    pub(super) fn longer(&self, by: f32) -> Self {
        let mut longer = self.clone();
        if let (false, [first, .., last]) = (self.closed, longer.points.as_mut_slice()) {
            // Out is on the left, so on is a quarter turn right of it.
            first.0 += first.1.left() * by;
            last.0 -= last.1.left() * by;
        }
        longer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_is_out_whichever_way_the_points_go() {
        let rect = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(30.0, 40.0));
        let corners = [rect.min, rect.right_top(), rect.max, rect.left_bottom()];
        for corners in [corners.to_vec(), corners.into_iter().rev().collect()] {
            let mut bounds = Rect::NOTHING;
            Outline::round(corners)
                .out(1.0)
                .for_each(|at| bounds.extend_with(at));
            assert_eq!(bounds, rect.expand(1.0));
        }
    }

    #[test]
    fn a_box_that_is_all_corner_is_a_circle() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(20.0));
        let outline = Outline::rect(rect, 99.0.into());
        assert_eq!(outline.len(), 32);
        let from_middle = |at: Pos2| at.distance(rect.center());
        assert!(
            outline
                .out(0.0)
                .all(|at| (from_middle(at) - 10.0).abs() < 0.01)
        );
    }

    #[test]
    fn a_line_gets_longer_at_both_ends() {
        let points = [0.0, 5.0, 10.0].map(|x| Pos2::new(x, 3.0));
        let line = Outline::along(points.to_vec()).longer(2.0);
        let across: Vec<f32> = line.out(0.0).map(|at| at.x).collect();
        assert_eq!(across, [-2.0, 5.0, 12.0]);
    }
}
