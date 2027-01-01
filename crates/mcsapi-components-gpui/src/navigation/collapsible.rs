//! shadcn's Collapsible.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Entity, FontWeight, IntoElement, KeyDownEvent,
    ParentElement, RenderOnce, Role, SharedString, Stateful, Styled, Window, div, prelude::*, px,
};

use super::fold::Fold;
use crate::{Measure, Tokens, actions::pressable};

/// What is told that it was opened or folded.
type Toggled = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// shadcn's Collapsible: a header that shows or hides its children. It
/// remembers whether it is open under its ID. A click, Enter and Space turn
/// it over, the right arrow key opens it and the left one folds it.
#[derive(IntoElement)]
#[must_use = "add it as a child"]
pub struct Collapsible {
    id: ElementId,
    title: SharedString,
    detail: Option<SharedString>,
    header: Option<AnyElement>,
    default_open: bool,
    held: Option<(bool, Toggled)>,
    divider: bool,
    children: Vec<AnyElement>,
}

impl Collapsible {
    /// A closed collapsible titled `title`. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: None,
            header: None,
            default_open: false,
            held: None,
            divider: false,
            children: Vec::new(),
        }
    }

    /// Starts open the first time it is shown.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Leaves it to the app whether it is open: `on_toggle` is told what a
    /// press asks for, and nothing moves until `open` says so too.
    pub fn held(
        mut self,
        open: bool,
        on_toggle: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.held = Some((open, Rc::new(on_toggle)));
        self
    }

    /// Says `detail` before the arrow, such as how much is in here.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Draws a rule under it. Several of these in a stack are shadcn's
    /// Accordion.
    pub fn divided(mut self) -> Self {
        self.divider = true;
        self
    }

    /// Draws `header` in place of the title, which still names it for screen
    /// readers. All of it is the button, so it holds no control of its own.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// What a screen reader calls it.
    fn name(&self) -> SharedString {
        match &self.detail {
            Some(detail) => format!("{}, {detail}", self.title).into(),
            None => self.title.clone(),
        }
    }

    /// What a press does: it turns `fold` over, or asks the app to where the
    /// app holds it, whose word `fold` takes over here.
    fn toggle(&self, fold: &Entity<Fold>, cx: &mut App) -> Toggled {
        let fold = fold.clone();
        let Some((open, toggled)) = &self.held else {
            return Rc::new(move |open, _, cx| fold.update(cx, |fold, cx| fold.set(*open, cx)));
        };
        fold.update(cx, |fold, _| fold.follow(*open));
        toggled.clone()
    }

    /// The button, without what it says.
    fn button(name: SharedString, toggle: Toggled, open: bool, tokens: &Tokens) -> Stateful<Div> {
        let clicked = toggle.clone();
        let on_click = move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            clicked(&!open, window, cx);
        };
        let (ring, hover) = (tokens.ring, tokens.hover);
        pressable("header".into(), false, Some(Rc::new(on_click)), tokens)
            .role(Role::Button)
            .aria_label(name)
            .aria_expanded(open)
            .tab_index(0)
            // Tab reaches it; only the keys show the ring, not a click.
            .focus(|style| style)
            .focus_visible(move |style| style.border_color(ring))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let asked = match event.keystroke.key.as_str() {
                    "right" => true,
                    "left" => false,
                    _ => return,
                };
                if event.keystroke.modifiers.modified() {
                    return;
                }
                cx.stop_propagation();
                if asked != open {
                    toggle(&asked, window, cx);
                }
            })
            .w_full()
            .min_h(Measure::control(44.0))
            .px(Measure::space(8.0))
            .gap(Measure::space(12.0))
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded(tokens.radius)
            .text_size(Measure::text(14.0))
            .text_color(tokens.foreground)
            .hover(move |style| style.bg(hover))
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Tokens::get(cx);
        let default_open = self.default_open;
        let fold = window.use_keyed_state(self.id.clone(), cx, move |_, _| Fold::new(default_open));
        let toggle = self.toggle(&fold, cx);
        let open = fold.read(cx).is_open();
        let arrow = fold.read(cx).arrow(t.foreground);
        let name = self.name();
        let title = self.title;
        let said = self.header.unwrap_or_else(|| {
            div()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(title)
                .into_any_element()
        });
        let header = Self::button(name, toggle, open, &t)
            .child(div().flex_1().min_w_0().child(said))
            .children(self.detail.map(|detail| div().flex_none().child(detail)))
            .child(arrow);
        let children = self.children;
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .when(self.divider, |item| {
                item.border_b_1().border_color(t.border)
            })
            .child(header)
            .when(open, |item| {
                item.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(Measure::space(4.0))
                        // Under the title, which stands inside a border.
                        .px(Measure::space(8.0) + px(1.0))
                        .pb(Measure::space(12.0))
                        .text_size(Measure::text(14.0))
                        .text_color(t.foreground)
                        .children(children),
                )
            })
    }
}
