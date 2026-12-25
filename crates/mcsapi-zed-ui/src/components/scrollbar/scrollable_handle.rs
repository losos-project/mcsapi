//! The scroll handles that a scrollbar can follow.

use std::any::Any;

use gpui::{
    Along, AnyElement, Axis as ScrollbarAxis, Bounds, Element, ListState, Pixels, Point,
    ScrollHandle, Size, UniformListScrollHandle,
};

use super::ScrollbarElement;

impl ScrollableHandle for UniformListScrollHandle {
    #[inline(never)]
    fn into_scrollbar_element(element: ScrollbarElement<Self>) -> AnyElement {
        element.into_any()
    }

    fn max_offset(&self) -> Point<Pixels> {
        self.0.borrow().base_handle.max_offset()
    }

    fn set_offset(&self, point: Point<Pixels>) {
        self.0.borrow().base_handle.set_offset(point);
    }

    fn offset(&self) -> Point<Pixels> {
        self.0.borrow().base_handle.offset()
    }

    fn viewport(&self) -> Bounds<Pixels> {
        self.0.borrow().base_handle.bounds()
    }
}

impl ScrollableHandle for ListState {
    #[inline(never)]
    fn into_scrollbar_element(element: ScrollbarElement<Self>) -> AnyElement {
        element.into_any()
    }

    fn max_offset(&self) -> Point<Pixels> {
        self.max_offset_for_scrollbar()
    }

    fn set_offset(&self, point: Point<Pixels>) {
        self.set_offset_from_scrollbar(point);
    }

    fn offset(&self) -> Point<Pixels> {
        self.scroll_px_offset_for_scrollbar()
    }

    fn drag_started(&self) {
        self.scrollbar_drag_started();
    }

    fn drag_ended(&self) {
        self.scrollbar_drag_ended();
    }

    fn viewport(&self) -> Bounds<Pixels> {
        self.viewport_bounds()
    }
}

impl ScrollableHandle for ScrollHandle {
    #[inline(never)]
    fn into_scrollbar_element(element: ScrollbarElement<Self>) -> AnyElement {
        element.into_any()
    }

    fn max_offset(&self) -> Point<Pixels> {
        self.max_offset()
    }

    fn set_offset(&self, point: Point<Pixels>) {
        self.set_offset(point);
    }

    fn offset(&self) -> Point<Pixels> {
        self.offset()
    }

    fn viewport(&self) -> Bounds<Pixels> {
        self.bounds()
    }
}

pub trait ScrollableHandle: 'static + Any + Sized + Clone {
    #[must_use]
    fn into_scrollbar_element(element: ScrollbarElement<Self>) -> AnyElement {
        element.into_any()
    }

    fn max_offset(&self) -> Point<Pixels>;
    fn set_offset(&self, point: Point<Pixels>);
    fn offset(&self) -> Point<Pixels>;
    fn viewport(&self) -> Bounds<Pixels>;
    fn drag_started(&self) {}
    fn drag_ended(&self) {}

    fn scrollable_along(&self, axis: ScrollbarAxis) -> bool {
        self.max_offset().along(axis) > Pixels::ZERO
    }
    fn content_size(&self) -> Size<Pixels> {
        self.viewport().size + self.max_offset().into()
    }
}
