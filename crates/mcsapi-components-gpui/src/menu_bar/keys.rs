//! The keys of an open menu.

use gpui::{App, KeyBinding};
use menu::{
    Cancel, Confirm, SelectChild, SelectFirst, SelectLast, SelectNext, SelectParent, SelectPrevious,
};

/// Binds the arrows, Home, End, Enter and Escape for open menus, those of a
/// [`super::MenuBar`] and of a right click. Call once at startup.
pub fn bind_menu_keys(cx: &mut App) {
    let context = Some("menu");
    cx.bind_keys([
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("home", SelectFirst, context),
        KeyBinding::new("end", SelectLast, context),
        KeyBinding::new("right", SelectChild, context),
        KeyBinding::new("left", SelectParent, context),
        KeyBinding::new("enter", Confirm, context),
        KeyBinding::new("space", Confirm, context),
        KeyBinding::new("escape", Cancel, context),
    ]);
}

#[cfg(test)]
mod tests {
    use gpui::{
        Context, FocusHandle, InteractiveElement as _, IntoElement, Render, TestAppContext, Window,
        actions, div,
    };
    use ui::ContextMenu;

    actions!(menu_keys_test, [First, Second]);

    struct Page {
        focus: FocusHandle,
        picked: Vec<&'static str>,
        menu: Option<gpui::Entity<ContextMenu>>,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            use gpui::ParentElement as _;
            div()
                .track_focus(&self.focus)
                .on_action(cx.listener(|this, _: &First, _, _| this.picked.push("first")))
                .on_action(cx.listener(|this, _: &Second, _, _| this.picked.push("second")))
                .children(self.menu.clone())
        }
    }

    #[gpui::test]
    fn the_arrows_choose_and_enter_picks(cx: &mut TestAppContext) {
        use gpui::Focusable as _;
        cx.update(|cx| {
            crate::install_theme(&mcsapi_ui::theme::Theme::dark(), cx);
            super::bind_menu_keys(cx);
        });
        let (page, cx) = cx.add_window_view(|window, cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            Page {
                focus,
                picked: Vec::new(),
                menu: None,
            }
        });
        page.update_in(cx, |page, window, cx| {
            let focus = page.focus.clone();
            let menu = ContextMenu::build(window, cx, |menu, _, _| {
                menu.context(focus)
                    .action("First", Box::new(First))
                    .action("Second", Box::new(Second))
            });
            window.focus(&menu.focus_handle(cx), cx);
            page.menu = Some(menu);
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("down down enter");
        page.read_with(cx, |page, _| assert_eq!(page.picked, ["second"]));
    }
}
