//! How tall a dialog's window gets.

use gpui::{App, Pixels, Window, px};

use crate::{Measure, NativeDialog};

impl NativeDialog {
    /// What a dialog leaves free of the screen: the bar and some air.
    const FREE: f32 = 80.0;

    /// The window's height for `content`, padding included. Content that is
    /// taller than the screen scrolls in it, so its buttons can be reached.
    pub(crate) fn fitting(content: Pixels, window: &Window, cx: &App) -> Pixels {
        // Wayland tells which screen a window is on only once it shows.
        let on = window.display(cx);
        let on = on.or_else(|| cx.displays().into_iter().next());
        let screen = on.map(|screen| screen.bounds().size.height);
        Self::within(content + Measure::space(Self::PADDING) * 2, screen)
    }

    fn within(wanted: Pixels, screen: Option<Pixels>) -> Pixels {
        screen.map_or(wanted, |screen| wanted.min(screen - px(Self::FREE)))
    }
}

#[cfg(test)]
mod tests {
    use super::NativeDialog;
    use gpui::px;

    #[test]
    fn a_dialog_is_never_taller_than_the_screen() {
        let screen = Some(px(380.0));
        assert_eq!(NativeDialog::within(px(200.0), screen), px(200.0));
        assert_eq!(NativeDialog::within(px(900.0), screen), px(300.0));
        assert_eq!(NativeDialog::within(px(900.0), None), px(900.0));
    }
}
