//! The keys in a dialog of its own window, in GPUI's test platform.

#![cfg(feature = "gpui")]

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, Entity, FocusHandle, IntoElement, KeyUpEvent, Keystroke, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*,
};
use mcsapi_components_gpui::{Input, NativeDialog, TextInput};
use mcsapi_ui::dialog::{ActionRole, DialogAction};

/// A dialog with a text in it, No and Yes.
struct Page {
    focus: FocusHandle,
    text: Entity<TextInput>,
    told: Rc<RefCell<Vec<String>>>,
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (told, closed) = (self.told.clone(), self.told.clone());
        let actions = [
            DialogAction::new("No", ActionRole::Cancel),
            DialogAction::new("Yes", ActionRole::Default),
        ];
        let row = NativeDialog::actions(&actions, move |index, _, _| {
            told.borrow_mut().push(format!("action {index}"));
        });
        let content = div().child(Input::new(&self.text)).child(row);
        NativeDialog::frame(window, cx, &self.focus, content, move |_, _| {
            closed.borrow_mut().push("escape".into());
        })
    }
}

impl Page {
    fn open(cx: &mut TestAppContext) -> (Rc<RefCell<Vec<String>>>, &mut VisualTestContext) {
        let told = Rc::<RefCell<Vec<String>>>::default();
        let (_, cx) = cx.add_window_view({
            let told = told.clone();
            move |_, cx| Self {
                focus: cx.focus_handle(),
                text: cx.new(TextInput::new),
                told,
            }
        });
        cx.run_until_parked();
        (told, cx)
    }

    /// Presses Enter and lets go of it, which is when GPUI clicks.
    fn enter(cx: &mut VisualTestContext) {
        cx.simulate_keystrokes("enter");
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").expect("a key"),
        });
    }
}

#[gpui::test]
fn escape_closes_it_from_wherever_the_keyboard_is(cx: &mut TestAppContext) {
    let (told, cx) = Page::open(cx);
    cx.simulate_keystrokes("escape");
    cx.update(gpui::Window::focus_next);
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    assert_eq!(*told.borrow(), ["escape", "escape"]);
}

#[gpui::test]
fn enter_presses_only_what_tab_has_reached(cx: &mut TestAppContext) {
    let (told, cx) = Page::open(cx);
    Page::enter(cx);
    assert!(told.borrow().is_empty());
    // The text, No, Yes.
    for _ in 0..3 {
        cx.update(gpui::Window::focus_next);
        cx.run_until_parked();
        Page::enter(cx);
    }
    assert_eq!(*told.borrow(), ["action 0", "action 1"]);
}
