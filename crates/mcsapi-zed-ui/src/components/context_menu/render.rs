//! How the menu is laid out: its rows, the open submenu and the documentation aside.

use super::{ContextMenu, DocumentationSide};
use crate::prelude::*;
use gpui::{Pixels, prelude::*, relative};
use theme::BufferLineHeight;

/// The text style and room that the menu and its aside are drawn with.
pub(super) struct MenuStyle {
    pub(super) font_size: Pixels,
    pub(super) font_family: SharedString,
    pub(super) line_height: DefiniteLength,
    pub(super) is_wide_window: bool,
}

impl Render for ContextMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme_settings = theme::theme_settings(cx);
        let ui_font_size = theme_settings.ui_font_size(cx);
        let ui_font_family = theme_settings.ui_font(cx).family.clone();
        // Menus can be deferred from inside elements that override the text
        // style (e.g. the editor with a custom `buffer_line_height`), so always
        // apply the default line height to render the same everywhere.
        let line_height = relative(BufferLineHeight::Comfortable.value());
        let window_size = window.viewport_size();
        let rem_size = window.rem_size();
        let is_wide_window = window_size.width / rem_size > rems_from_px(800_f32).0;

        let style = MenuStyle {
            font_size: ui_font_size,
            font_family: ui_font_family,
            line_height,
            is_wide_window,
        };

        let submenu_container = self.place_submenu();
        let focus_submenu = submenu_container
            .as_ref()
            .map(|(_, submenu, _, _)| submenu.read(cx).focus_handle.clone());
        let aside = self.documentation_aside.clone();

        if let Some(focus_handle) = focus_submenu.as_ref() {
            window.focus(focus_handle, cx);
        }

        if style.is_wide_window {
            let menu_bounds = self.main_menu_observed_bounds.get();
            let trigger_bounds = self
                .documentation_aside
                .as_ref()
                .and_then(|(ix, _)| self.aside_trigger_bounds.borrow().get(ix).copied());

            let trigger_position = match (menu_bounds, trigger_bounds) {
                (Some(menu_bounds), Some(trigger_bounds)) => {
                    let relative_top = trigger_bounds.origin.y - menu_bounds.origin.y;
                    let height = trigger_bounds.size.height;
                    Some((relative_top, height))
                }
                _ => None,
            };

            div()
                .relative()
                .child(self.render_panel(&style, window, cx))
                // Only render the aside once we have trigger bounds to avoid flicker.
                .when_some(trigger_position, |this, (top, height)| {
                    this.children(aside.map(|(_, aside)| {
                        h_flex()
                            .absolute()
                            .when(aside.side == DocumentationSide::Left, |el| {
                                el.right_full().mr_1()
                            })
                            .when(aside.side == DocumentationSide::Right, |el| {
                                el.left_full().ml_1()
                            })
                            .top(top)
                            .h(height)
                            .child(aside.render(&style, cx))
                    }))
                })
                .when_some(
                    submenu_container,
                    |this, (ix, submenu, offset, flip_left)| {
                        this.child(
                            self.render_submenu_container(ix, submenu, offset, flip_left, cx),
                        )
                    },
                )
        } else {
            v_flex()
                .w_full()
                .relative()
                .gap_1()
                .justify_end()
                .children(aside.map(|(_, aside)| aside.render(&style, cx)))
                .child(self.render_panel(&style, window, cx))
                .when_some(
                    submenu_container,
                    |this, (ix, submenu, offset, flip_left)| {
                        this.child(
                            self.render_submenu_container(ix, submenu, offset, flip_left, cx),
                        )
                    },
                )
        }
    }
}
