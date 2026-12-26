//! Names for the types of the closures that components keep until they are drawn.

use crate::ToggleState;
use gpui::{AnyElement, AnyView, App, ClickEvent, Entity, MouseDownEvent, Window};
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// Runs when an element is clicked.
pub(crate) type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A [`ClickHandler`] that several elements of one component run.
pub(crate) type SharedClickHandler = Arc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Runs with the new state when a checkbox or a switch is clicked.
pub(crate) type SharedToggleHandler = Rc<dyn Fn(&ToggleState, &mut Window, &mut App)>;

/// Runs when the pointer enters an element (`true`) or leaves it (`false`).
pub(crate) type HoverHandler = Box<dyn Fn(&bool, &mut Window, &mut App)>;

/// Runs when a mouse button goes down on an element.
pub(crate) type MouseDownHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// Runs when something happened that needs no description, such as a menu that opened.
pub(crate) type SharedWindowHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Makes the view of a tooltip when it appears.
pub(crate) type TooltipBuilder = Box<dyn Fn(&mut Window, &mut App) -> AnyView>;

/// A [`TooltipBuilder`] that more than one element or frame uses.
pub(crate) type SharedTooltipBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyView>;

/// Makes an element each time that its component is drawn.
pub(crate) type ElementBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Makes the menu that a trigger opens, or nothing where no menu should open.
pub(crate) type MenuBuilder<M> = Rc<dyn Fn(&mut Window, &mut App) -> Option<Entity<M>>>;

/// The menu that is open now, which its element and its handlers share.
pub(crate) type SharedMenu<M> = Rc<RefCell<Option<Entity<M>>>>;
