//! The documentation shown beside the menu for the row under the pointer.

use super::{ContextMenu, render::MenuStyle};
use crate::{prelude::*, utils::WithRemSize};
use gpui::{AnyElement, App, Stateful, canvas, prelude::*};
use std::rc::Rc;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum DocumentationSide {
    Left,
    Right,
}

#[derive(Clone)]
pub struct DocumentationAside {
    pub side: DocumentationSide,
    pub render: Rc<dyn Fn(&mut App) -> AnyElement>,
}

impl DocumentationAside {
    pub fn new(side: DocumentationSide, render: Rc<dyn Fn(&mut App) -> AnyElement>) -> Self {
        Self { side, render }
    }

    pub(super) fn render(self, style: &MenuStyle, cx: &mut Context<ContextMenu>) -> WithRemSize {
        WithRemSize::new(style.font_size)
            .occlude()
            .font_family(style.font_family.clone())
            .line_height(style.line_height)
            .elevation_2(cx)
            .w_full()
            .p_2()
            .overflow_hidden()
            .when(style.is_wide_window, gpui::Styled::max_w_96)
            .when(!style.is_wide_window, gpui::Styled::max_w_48)
            .child((self.render)(cx))
    }
}

impl ContextMenu {
    /// Shows `documentation_aside` while the pointer is over the row, and measures the row to
    /// place the aside beside it.
    pub(super) fn with_documentation_aside(
        &self,
        this: Stateful<Div>,
        ix: usize,
        documentation_aside: &Option<DocumentationAside>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let aside_trigger_bounds = self.aside_trigger_bounds.clone();

        this.when_some(documentation_aside.clone(), |this, documentation_aside| {
            this.occlude()
                .on_hover(cx.listener(move |menu, hovered, _, cx| {
                    if *hovered {
                        menu.documentation_aside = Some((ix, documentation_aside.clone()));
                    } else if matches!(menu.documentation_aside, Some((id, _)) if id == ix) {
                        menu.documentation_aside = None;
                    }
                    cx.notify();
                }))
        })
        .when(documentation_aside.is_some(), |this| {
            this.child(
                canvas(
                    {
                        let aside_trigger_bounds = aside_trigger_bounds.clone();
                        move |bounds, _window, _cx| {
                            aside_trigger_bounds.borrow_mut().insert(ix, bounds);
                        }
                    },
                    |_bounds, _state, _window, _cx| {},
                )
                .size_full()
                .absolute()
                .top_0()
                .left_0(),
            )
        })
    }
}
