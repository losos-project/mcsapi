//! The element that lays out and paints a scrollbar.

use std::ops::Not;

use gpui::{
    AnyElement, App, Bounds, ContentMask, DispatchPhase, Edges, Element, ElementId, Entity,
    GlobalElementId, HitboxBehavior, IntoElement, LayoutId, Pixels, Point, Position, Style, Window,
    relative, size,
};

use super::{
    ScrollableHandle, ScrollbarPrepaintState, layout::ScrollbarPosition, state::ScrollbarState,
};

pub struct ScrollbarElement<T: ScrollableHandle> {
    pub(super) origin: Point<Pixels>,
    pub(super) state: Entity<ScrollbarState<T>>,
}

impl<T: ScrollableHandle> Element for ScrollbarElement<T> {
    type RequestLayoutState = ();
    type PrepaintState = Option<(ScrollbarPrepaintState, Option<f32>)>;

    fn id(&self) -> Option<ElementId> {
        Some(("scrollbar_animation", self.state.entity_id()).into())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let scrollbar_style = Style {
            position: Position::Absolute,
            inset: Edges::default(),
            size: size(relative(1.), relative(1.)).map(Into::into),
            ..Default::default()
        };

        (window.request_layout(scrollbar_style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let prepaint_state = self
            .state
            .read(cx)
            .disabled()
            .not()
            .then(|| ScrollbarPrepaintState {
                position: {
                    let scroll_handle = self.state.read(cx).scroll_handle();
                    ScrollbarPosition {
                        offset: scroll_handle.offset(),
                        max_offset: scroll_handle.max_offset(),
                    }
                },
                thumbs: self.layout_thumbs(bounds, window, cx),
                parent_bounds_hitbox: window.insert_hitbox(bounds, HitboxBehavior::Normal),
            });
        if prepaint_state.as_ref().is_some_and(|state| {
            let scrollbar_state = self.state.read(cx);
            state.should_show_scrollbars(
                scrollbar_state.last_prepaint_state.as_ref(),
                scrollbar_state.reveal_policy,
            )
        }) {
            self.state
                .update(cx, |state, cx| state.show_scrollbars(window, cx));
        }

        prepaint_state.map(|state| {
            let autohide_delta = self.advance_autohide(id, window, cx);
            (state, autohide_delta)
        })
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        Bounds { origin, size }: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint_state: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some((prepaint_state, autohide_fade)) = prepaint_state.take() else {
            return;
        };

        let bounds = Bounds::new(self.origin + origin, size);
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            let capture_phase;

            if self.state.read(cx).visible() {
                if self.state.read(cx).thumb_state.is_dragging() {
                    capture_phase = DispatchPhase::Capture;
                } else {
                    capture_phase = DispatchPhase::Bubble;
                }

                self.paint_thumbs(&prepaint_state.thumbs, autohide_fade, window, cx);
            } else {
                capture_phase = DispatchPhase::Bubble;
            }

            self.state.update(cx, |state, _| {
                state.last_prepaint_state = Some(prepaint_state);
            });

            self.listen_for_mouse_down(capture_phase, window);
            self.listen_for_scroll_wheel(window);
            self.listen_for_mouse_move(capture_phase, window);
            self.listen_for_mouse_up(capture_phase, window);
        });
    }
}

impl<T: ScrollableHandle> IntoElement for ScrollbarElement<T> {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }

    fn into_any_element(self) -> AnyElement {
        T::into_scrollbar_element(self)
    }
}
