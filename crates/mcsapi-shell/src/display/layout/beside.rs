//! Placing displays beside each other, without a gap the pointer could not
//! cross and without covering one another.

use mcsapi::Geometry;

use super::{DisplayLayout, Wanted};

impl DisplayLayout {
    /// Where a display goes that is wanted at `wanted`, beside `others`:
    /// right there when it touches one of them and covers none, and
    /// otherwise at the nearest place where it does, level with the one
    /// beside it when it nearly was.
    #[must_use]
    pub fn beside(wanted: Geometry, others: &[Geometry]) -> Geometry {
        let free = |area: &Geometry| others.iter().all(|other| !other.overlaps(*area));
        if others.is_empty()
            || free(&wanted) && others.iter().any(|other| Spot(*other).touches(wanted))
        {
            return wanted;
        }
        let places = others.iter().flat_map(|other| Spot(*other).around(wanted));
        places
            .filter(free)
            .min_by_key(|place| Spot(*place).distance(wanted))
            .unwrap_or(wanted)
    }

    /// The areas of displays wanted at `wanted`, in the same order. The
    /// first one is where it is wanted, and those nobody placed go to the
    /// right of the rest.
    pub(super) fn places(wanted: &[Wanted]) -> Vec<Geometry> {
        let mut done: Vec<Option<Geometry>> = vec![None; wanted.len()];
        let mut placed: Vec<Geometry> = Vec::new();
        while placed.len() < wanted.len() {
            let waiting = (0..wanted.len()).filter(|index| done[*index].is_none());
            // The one that moves least, so that one that touches only a
            // display further down the list waits for it.
            let next = waiting.map(|index| {
                let Wanted { at, size } = wanted[index];
                let end = placed.iter().copied().reduce(Geometry::merge);
                let end = end.map_or((0, 0), |all| (all.loc.x + all.size.w, all.loc.y));
                let wanted = Geometry::new(at.unwrap_or(end).into(), size.into());
                let place = Self::beside(wanted, &placed);
                let first = index > 0 && placed.is_empty();
                (
                    (first, at.is_none(), Spot(place).distance(wanted)),
                    index,
                    place,
                )
            });
            let Some((_, index, place)) = next.min_by_key(|(order, index, _)| (*order, *index))
            else {
                break;
            };
            done[index] = Some(place);
            placed.push(place);
        }
        done.into_iter().flatten().collect()
    }
}

/// A place for a display.
struct Spot(Geometry);

impl Spot {
    /// How far apart the corners of the two are, squared.
    fn distance(&self, other: Geometry) -> i64 {
        let by = self.0.loc - other.loc;
        let (across, down) = (i64::from(by.x), i64::from(by.y));
        across * across + down * down
    }

    /// Whether the two share a part of an edge.
    fn touches(&self, other: Geometry) -> bool {
        let end = |area: Geometry| area.loc + area.size.to_point();
        let (from, to) = (self.0.loc, end(self.0));
        let (start, stop) = (other.loc, end(other));
        let beside = to.x == start.x || stop.x == from.x;
        let stacked = to.y == start.y || stop.y == from.y;
        beside && from.y < stop.y && start.y < to.y || stacked && from.x < stop.x && start.x < to.x
    }

    /// The places on each side of this one nearest to `wanted`.
    fn around(&self, wanted: Geometry) -> [Geometry; 4] {
        let (from, own, size) = (self.0.loc, self.0.size, wanted.size);
        let across = Self::level((wanted.loc.x, size.w), (from.x, own.w));
        let down = Self::level((wanted.loc.y, size.h), (from.y, own.h));
        [
            (from.x + own.w, down),
            (from.x - size.w, down),
            (across, from.y + own.h),
            (across, from.y - size.h),
        ]
        .map(|corner| Geometry::new(corner.into(), size))
    }

    /// Where along an edge `(start, length)` a display `(at, size)` goes:
    /// level with either end when it is near it, and always beside enough of
    /// the edge for the pointer to find the way over.
    fn level((at, size): (i32, i32), (start, length): (i32, i32)) -> i32 {
        let least = size.min(length);
        let end = start + length - size;
        let ends = [start, end].into_iter();
        let near = ends
            .filter(|to| (at - to).abs() <= least / 8)
            .min_by_key(|to| (at - to).abs());
        near.unwrap_or_else(|| at.clamp(start - size + least / 4, start + length - least / 4))
    }
}
