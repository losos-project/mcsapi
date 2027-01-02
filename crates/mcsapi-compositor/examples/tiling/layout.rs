//! Where windows and the dock go.

use mcsapi::Geometry;
use mcsapi_compositor::{Placement, Shell};

use super::Tiling;

pub(super) const TITLE_BAR: i32 = 26;
const GAP: i32 = 6;
const DOCK: (i32, i32) = (420, 56);

impl Tiling {
    /// A floating dock centred near the bottom edge.
    pub(super) fn dock(&self) -> Geometry {
        Geometry::new(
            ((self.size.0 - DOCK.0) / 2, self.size.1 - DOCK.1 - 24).into(),
            DOCK.into(),
        )
    }

    /// Every window of the active workspace, under its title bar.
    pub(super) fn arranged(&self) -> Vec<Placement> {
        let bounds = Geometry::new(
            (GAP, GAP).into(),
            (self.size.0 - 2 * GAP, self.size.1 - 2 * GAP).into(),
        );
        let focused = self.focused();
        let Ok(placements) = self.desktop.active().arrange(bounds) else {
            return Vec::new();
        };
        placements
            .map(|p| {
                let g = p.geometry;
                let frame = Geometry::new(
                    (g.loc.x + GAP / 2, g.loc.y + GAP / 2).into(),
                    (g.size.w - GAP, g.size.h - GAP).into(),
                );
                let client = Geometry::new(
                    (frame.loc.x, frame.loc.y + TITLE_BAR).into(),
                    (frame.size.w, (frame.size.h - TITLE_BAR).max(1)).into(),
                );
                Placement {
                    window: p.window,
                    frame,
                    client,
                    focused: focused == Some(p.window),
                    tiled: mcsapi_compositor::Edges::ALL,
                    extent: mcsapi_compositor::Extent::Usual,
                    motion: None,
                    keeps_awake: true,
                }
            })
            .collect()
    }
}
