//! A dialog in a window of its own.

use std::rc::Rc;

use gpui::{
    App, Div, IntoElement, KeyDownEvent, ParentElement, SharedString, Styled, Window, canvas, div,
    prelude::*, px,
};

use mcsapi_ui::dialog::{ActionRole, DialogAction, ParentWindow};

use super::escape_listener;
use crate::{Button, ButtonVariant, Handler, Measure, ScrollArea, Tokens};

/// A dialog in a window of its own: a native, modal child of the active
/// window (`gpui::WindowKind::Dialog`, so `xdg_dialog_v1` on Wayland and a
/// transient dialog on X11), titled `title` by the window system and
/// centered on the display. The window system keeps it over its parent and
/// the parent takes no input until it closes.
///
/// The view `build` makes is the window's root. Draw it with
/// [`NativeDialog::frame`] for the theme's background, padding, focus and a
/// window that fits its content, and close it with `window.remove_window()`.
#[must_use = "open it with `dialog.open(cx, ...)`"]
pub struct NativeDialog {
    title: SharedString,
    width: f32,
    parent: ParentWindow,
}

impl NativeDialog {
    /// Padding around the content, the same as [`Dialog`](super::Dialog)'s.
    pub const PADDING: f32 = 24.0;

    /// A dialog window titled `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: 420.0,
            parent: ParentWindow::None,
        }
    }

    /// Sets the content width (default 420).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Names another process's window the dialog belongs to, as a portal
    /// request's `parent_window` does. Without it the parent is this app's
    /// active window, or none, and the dialog stands alone.
    ///
    /// Not attached yet: GPUI parents a dialog only to its own windows, and
    /// importing an xdg-foreign handle (or setting an X11 transient-for on
    /// another client's window) needs GPUI's Wayland and X11 backends to
    /// learn it, and the mcsapi compositor to serve `zxdg_importer_v2`.
    /// Until then a dialog given one opens as a standalone modal dialog,
    /// centered, which is what the portal frontend falls back to as well.
    pub fn parent(mut self, parent: ParentWindow) -> Self {
        self.parent = parent;
        self
    }

    /// The window [`NativeDialog::parent`] named.
    #[must_use]
    pub fn parent_window(&self) -> &ParentWindow {
        &self.parent
    }

    /// The dialog's button row, right-aligned in reading order:
    /// [`ActionRole::Default`] as the primary button, [`ActionRole::Cancel`]
    /// as an outline one, and the rest as ghost buttons. `on_action` gets
    /// the index of the action pressed, or of the default when Enter is
    /// pressed. Escape is [`NativeDialog::frame`]'s, so pass the cancel to
    /// its `on_escape`.
    pub fn actions(
        actions: &[DialogAction],
        on_action: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Div {
        let on_action: Handler<usize> = Rc::new(on_action);
        let mut row = div()
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(Measure::space(8.0));
        for (index, action) in actions.iter().enumerate() {
            let variant = match action.role {
                ActionRole::Default => ButtonVariant::Default,
                ActionRole::Cancel => ButtonVariant::Outline,
                ActionRole::Other => ButtonVariant::Ghost,
            };
            let on_action = on_action.clone();
            row = row.child(
                Button::new(action.label.clone())
                    .variant(variant)
                    .on_click(move |_, window, cx| on_action(&index, window, cx)),
            );
        }
        if let Some(default) = DialogAction::default_index(actions) {
            row = row.child(
                canvas(
                    |_, _, _| {},
                    move |_, (), window, _| {
                        let on_action = on_action.clone();
                        window.on_key_event(move |event: &KeyDownEvent, phase, window, cx| {
                            if phase.bubble() && event.keystroke.key == "enter" {
                                on_action(&default, window, cx);
                            }
                        });
                    },
                )
                .size_0(),
            );
        }
        row
    }

    /// Opens the window with the view `build` makes. It starts with a guess
    /// at its height, which [`NativeDialog::frame`] corrects on the first frame.
    ///
    /// The task fails when the platform cannot open a window.
    pub fn open<V: Render + 'static>(
        self,
        cx: &mut App,
        build: impl FnOnce(&mut Window, &mut gpui::Context<V>) -> V + 'static,
    ) -> gpui::Task<gpui::Result<gpui::WindowHandle<V>>> {
        let size = gpui::size(
            px(self.width) + Measure::space(Self::PADDING) * 2,
            px(200.0),
        );
        let options = gpui::WindowOptions {
            window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::centered(
                None, size, cx,
            ))),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(self.title),
                ..Default::default()
            }),
            kind: gpui::WindowKind::Dialog,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        };
        cx.open_window(options, |window, cx| cx.new(|cx| build(window, cx)))
    }

    /// The root element for a dialog window's view: `content` on the
    /// theme's background with [`NativeDialog::PADDING`] around it, resizing the
    /// window to the content's height or the screen's, and calling `on_escape` when
    /// Escape is pressed. `focus` is the view's; the frame takes it on the
    /// first frame, because a window with nothing focused gets no keys.
    pub fn frame(
        window: &mut Window,
        cx: &mut App,
        focus: &gpui::FocusHandle,
        content: impl IntoElement,
        on_escape: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Div {
        if window.focused(cx).is_none() {
            window.focus(focus, cx);
        }
        let t = Tokens::get(cx);
        let width = window.viewport_size().width;
        let measured = div().relative().flex().flex_col().child(content).child(
            canvas(
                move |bounds, window, cx| {
                    let wanted = Self::fitting(bounds.size.height, window, cx);
                    if (window.viewport_size().height - wanted).abs() > px(1.0) {
                        window.resize(gpui::size(width, wanted));
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .size_full(),
        );
        div()
            .track_focus(focus)
            .size_full()
            .p(Measure::space(Self::PADDING))
            .bg(t.background)
            .text_color(t.foreground)
            .line_height(Measure::leading())
            .flex()
            .child(
                ScrollArea::down("native-dialog")
                    .bar_outside(10.0)
                    .child(measured),
            )
            .child(escape_listener(Rc::new(on_escape)))
    }
}
