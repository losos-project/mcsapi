//! What a popover menu remembers within a frame and between frames.

use std::{cell::RefCell, rc::Rc};

use gpui::{AnyElement, App, Bounds, Entity, LayoutId, ManagedView, Pixels, Window};

pub(super) struct PopoverMenuHandleState<M> {
    pub(super) menu_builder: Rc<dyn Fn(&mut Window, &mut App) -> Option<Entity<M>>>,
    pub(super) menu: Rc<RefCell<Option<Entity<M>>>>,
    pub(super) on_open: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

pub struct PopoverMenuElementState<M> {
    pub(super) menu: Rc<RefCell<Option<Entity<M>>>>,
    pub(super) child_bounds: Option<Bounds<Pixels>>,
}

impl<M> Clone for PopoverMenuElementState<M> {
    fn clone(&self) -> Self {
        Self {
            menu: Rc::clone(&self.menu),
            child_bounds: self.child_bounds,
        }
    }
}

impl<M> Default for PopoverMenuElementState<M> {
    fn default() -> Self {
        Self {
            menu: Rc::default(),
            child_bounds: None,
        }
    }
}

pub struct PopoverMenuFrameState<M: ManagedView> {
    pub(super) child_layout_id: Option<LayoutId>,
    pub(super) child_element: Option<AnyElement>,
    pub(super) menu_element: Option<AnyElement>,
    pub(super) menu_handle: Rc<RefCell<Option<Entity<M>>>>,
}
