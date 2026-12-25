//! Where an open submenu goes, and the container that holds it there.

use super::{ContextMenu, HoverTarget, submenu::SubmenuState};
use crate::prelude::*;
use gpui::{Anchor, Entity, anchored, canvas};

impl ContextMenu {
    /// Lines the open submenu up with its row once both have been measured. Returns the row, the
    /// submenu, its offset from the top of the menu and whether it opens to the left.
    pub(super) fn place_submenu(&mut self) -> Option<(usize, Entity<ContextMenu>, Pixels, bool)> {
        let SubmenuState::Open(open_submenu) = &mut self.submenu_state else {
            return None;
        };
        let offset = if let Some(offset) = open_submenu.offset {
            offset
        } else {
            let menu_bounds = self.main_menu_observed_bounds.get()?;
            let trigger_bounds = open_submenu
                .trigger_bounds
                .or_else(|| self.submenu_trigger.bounds.get())?;
            trigger_bounds.origin.y - menu_bounds.origin.y
        };
        open_submenu.offset = Some(offset);

        Some((
            open_submenu.item_index,
            open_submenu.entity.clone(),
            offset,
            open_submenu.flip_left,
        ))
    }

    /// An invisible layer that notes where this menu or its submenu is on the screen.
    pub(super) fn measure_bounds(&self) -> impl IntoElement + use<> {
        let observed_bounds = self.main_menu_observed_bounds.clone();
        canvas(
            move |bounds, _window, _cx| observed_bounds.set(Some(bounds)),
            |_bounds, _state, _window, _cx| {},
        )
        .size_full()
        .absolute()
        .top_0()
        .left_0()
    }

    pub(super) fn render_submenu_container(
        &self,
        ix: usize,
        submenu: Entity<ContextMenu>,
        offset: Pixels,
        flip_left: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(("submenu-container", ix))
            .absolute()
            .top(offset)
            .when(flip_left, |this| this.right_full().mr_neg_0p5())
            .when(!flip_left, |this| this.left_full().ml_neg_0p5())
            .on_hover(cx.listener(|this, hovered, _, _| {
                if *hovered {
                    this.hover_target = HoverTarget::Submenu;
                }
            }))
            .child(
                anchored()
                    .anchor(if flip_left {
                        Anchor::TopRight
                    } else {
                        Anchor::TopLeft
                    })
                    .snap_to_window_with_margin(px(8.0))
                    .child(
                        div()
                            .id(("submenu-hover-zone", ix))
                            .occlude()
                            .child(self.measure_bounds())
                            .child(submenu),
                    ),
            )
    }
}
