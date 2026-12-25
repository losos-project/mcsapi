//! Paints the thumbs and tracks of a scrollbar.

use gpui::{
    App, Axis as ScrollbarAxis, BorderStyle, Bounds, Corners, CursorStyle, Edges, Hsla, Pixels,
    Window, quad,
};
use theme::ActiveTheme as _;

use super::{
    BORDER_WIDTH, ScrollableHandle, ScrollbarElement, ScrollbarStyle, layout::ScrollbarLayout,
    pointer::ThumbState, state::TrackColors,
};

impl<T: ScrollableHandle> ScrollbarElement<T> {
    /// Paints the thumbs, each on top of its track if it has one.
    pub(super) fn paint_thumbs(
        &self,
        thumbs: &[ScrollbarLayout],
        autohide_fade: Option<f32>,
        window: &mut Window,
        cx: &App,
    ) {
        let colors = cx.theme().colors();
        let state = self.state.read(cx);
        let thumb_state = &state.thumb_state;
        let style = state.style;

        for ScrollbarLayout {
            thumb_bounds,
            cursor_hitbox,
            axis,
            reserved_space,
            track_config,
            ..
        } in thumbs
        {
            const MAXIMUM_OPACITY: f32 = 0.7;
            let (thumb_base_color, hovered) = match thumb_state {
                ThumbState::Dragging(dragged_axis, _) if dragged_axis == axis => {
                    (colors.scrollbar_thumb_active_background, false)
                }
                ThumbState::Hover(hovered_axis) if hovered_axis == axis => {
                    (colors.scrollbar_thumb_hover_background, true)
                }
                _ => (colors.scrollbar_thumb_background, false),
            };

            let blend_color = track_config
                .as_ref()
                .map(|(_, colors)| colors.background)
                .unwrap_or(colors.surface_background);

            let blending_color = if hovered || reserved_space.needs_scroll_track() {
                blend_color
            } else {
                blend_color.min(blend_color.alpha(MAXIMUM_OPACITY))
            };

            let mut thumb_color = blending_color.blend(thumb_base_color);

            if !hovered && let Some(fade) = autohide_fade {
                thumb_color.fade_out(fade);
            }

            if let Some((track_bounds, colors)) = track_config {
                paint_track(*track_bounds, colors, *axis, autohide_fade, window, cx);
            }

            window.paint_quad(quad(
                *thumb_bounds,
                match style {
                    ScrollbarStyle::Regular => {
                        Corners::all(Pixels::MAX).clamp_radii_for_quad_size(thumb_bounds.size)
                    }
                    ScrollbarStyle::Editor => Corners::default(),
                },
                thumb_color,
                Edges::default(),
                Hsla::transparent_black(),
                BorderStyle::default(),
            ));

            if thumb_state.is_dragging() {
                window.set_window_cursor_style(CursorStyle::Arrow);
            } else {
                window.set_cursor_style(CursorStyle::Arrow, cursor_hitbox);
            }
        }
    }
}

/// Paints the track behind a thumb, and its border if it has one.
fn paint_track(
    track_bounds: Bounds<Pixels>,
    colors: &TrackColors,
    axis: ScrollbarAxis,
    autohide_fade: Option<f32>,
    window: &mut Window,
    cx: &App,
) {
    let has_border = colors.has_border;

    let mut track_color = colors.background;
    if let Some(fade) = autohide_fade
        && !has_border
    {
        track_color.fade_out(fade);
    }

    let border_edges = has_border
        .then(|| match axis {
            ScrollbarAxis::Horizontal => Edges {
                top: BORDER_WIDTH,
                ..Default::default()
            },
            ScrollbarAxis::Vertical => Edges {
                left: BORDER_WIDTH,
                ..Default::default()
            },
        })
        .unwrap_or_default();

    let border_color = if has_border {
        cx.theme().colors().border_variant.opacity(0.6)
    } else {
        Hsla::transparent_black()
    };

    window.paint_quad(quad(
        track_bounds,
        Corners::default(),
        track_color,
        border_edges,
        border_color,
        BorderStyle::Solid,
    ));
}
