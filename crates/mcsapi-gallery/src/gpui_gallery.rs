//! The gallery drawn with GPUI and `mcsapi-components-gpui`.
//!
//! [`GalleryView`] lists the catalogue's [`Specimen`](crate::Specimen)s; `RENDERERS` maps each specimen name to a function that draws its GPUI
//! version. The crate's tests fail while a specimen has no renderer.

use gpui::{
    App, Bounds, Context, Div, Entity, TitlebarOptions, Window, WindowBounds, WindowOptions,
    prelude::*, px, size,
};
use mcsapi::Desktop;
use mcsapi_components_gpui::{TextInput, Tokens};

mod buttons;
mod cards;
mod dialog_windows;
mod dialogs;
mod disclosure;
mod loading;
mod menus;
mod navigation;
mod notices;
mod page;
mod pickers;
mod rows;
mod scrolling;
mod shapes;
mod shell;
mod sidebar;
mod state;
mod switches;
#[cfg(test)]
mod tests;
mod text_fields;
mod type_scale;

use rows::{any, row, rows};

type Renderer = fn(&mut GalleryView, &Tokens, &mut Window, &mut Context<GalleryView>) -> Div;

/// Each specimen's GPUI renderer, by specimen name.
pub(crate) const RENDERERS: &[(&str, Renderer)] = &[
    ("Button", buttons::button),
    ("Badge", buttons::badge),
    ("Toggle", switches::toggle),
    ("Toggle Group", pickers::toggle_group),
    ("Kbd", buttons::kbd),
    ("Input", text_fields::input),
    ("Textarea", text_fields::textarea),
    ("Label", text_fields::label),
    ("Checkbox", switches::checkbox),
    ("Switch", switches::switch),
    ("Radio Group", pickers::radio_group),
    ("Slider", pickers::slider),
    ("Select", pickers::select),
    ("Card", cards::card),
    ("Alert", cards::alert),
    ("Error Alert", cards::error_alert),
    ("Avatar", shapes::avatar),
    ("Separator", shapes::separator),
    ("Progress", loading::progress),
    ("Spinner", loading::spinner),
    ("Skeleton", loading::skeleton),
    ("Empty", cards::empty),
    ("Aspect Ratio", shapes::aspect_ratio),
    ("Typography", type_scale::type_scale),
    ("Tabs", navigation::tabs),
    ("Breadcrumb", navigation::breadcrumbs),
    ("Pagination", navigation::pagination),
    ("Menu Bar", menus::menu_bar),
    ("Collapsible", disclosure::collapsible),
    ("Accordion", disclosure::accordion),
    ("Table", navigation::table),
    ("Scroll Area", scrolling::scroll_area),
    ("Dialog", dialogs::dialog),
    ("Alert Dialog", dialogs::alert_dialog),
    ("Native Dialog", dialog_windows::native_dialog),
    ("Error Dialog", dialog_windows::error_dialog),
    ("Tooltip", notices::tooltips),
    ("Toast", notices::toast_demo),
    ("On-Screen Display", notices::osd_demo),
    ("Workspace Bar", shell::workspace_bar),
];

/// Where the window starts.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Theme preset name; the desktop theme when `None`.
    pub preset: Option<String>,
    /// Initial search text.
    pub search: Option<String>,
    /// Specimen to show alone.
    pub selected: Option<String>,
    /// Draws at the sizes for a mouse, not for a touchscreen.
    pub compact: bool,
}

/// Opens the gallery in a GPUI window and runs until it closes.
///
/// # Panics
/// When the window cannot be opened, as on a machine without a display.
pub fn run(options: Options) {
    gpui_platform::application()
        .with_assets(mcsapi_components_gpui::Assets::new())
        .run(move |cx: &mut App| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            mcsapi_components_gpui::bind_menu_keys(cx);
            let bounds = Bounds::centered(None, size(px(1200.0), px(800.0)), cx);
            let window = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("mcsapi widget gallery".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |window, cx| cx.new(|cx| GalleryView::new(&options, window, cx)),
            );
            cx.spawn(async move |_| {
                window.await.expect("the gallery window opens");
            })
            .detach();
            // Quits with the gallery's window, not with a dialog window the
            // Error Dialog specimen opened.
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            cx.activate(true);
        });
}

/// The toggles that are pressed.
#[derive(Default)]
struct TextStyle {
    bold: bool,
    italic: bool,
    underline: bool,
}

/// The checkboxes that are checked.
struct Agreed {
    terms: bool,
    updates: bool,
}

/// The switches that are on.
struct Network {
    airplane: bool,
    wifi: bool,
}

/// The dialog that covers the window.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OpenDialog {
    Profile,
    Delete,
    Publish,
}

/// The gallery's root view.
pub struct GalleryView {
    preset: usize,
    compact: bool,
    selected: Option<&'static str>,
    search: Entity<TextInput>,
    // Actions
    text_style: TextStyle,
    align: Option<usize>,
    view: Option<usize>,
    // Forms
    name: Entity<TextInput>,
    password: Entity<TextInput>,
    read_only: Entity<TextInput>,
    message: Entity<TextInput>,
    read_only_area: Entity<TextInput>,
    email: Entity<TextInput>,
    agreed: Agreed,
    network: Network,
    density: usize,
    volume: f32,
    step: f32,
    fruit: Option<usize>,
    timezone: Option<usize>,
    // Navigation
    tab: usize,
    crumb: Option<usize>,
    short: usize,
    long: usize,
    // Overlays
    open_dialog: Option<OpenDialog>,
    profile_name: Entity<TextInput>,
    answer: Option<String>,
    // Shell
    desktop: Desktop,
}
