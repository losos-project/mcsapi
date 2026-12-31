//! Apps say where on the session bus their menus are, over a real connection.

mod app;
mod desktop;
mod gtk_shell;

use desktop::Desktop;
use mcsapi_shell::{BusMenu, GtkMenu};

fn dbusmenu(path: &str) -> BusMenu {
    BusMenu::Dbusmenu {
        service: ":1.7".to_owned(),
        path: path.to_owned(),
    }
}

#[test]
fn a_qt_app_names_its_menu_and_takes_it_back() {
    let mut desktop = Desktop::default();
    let mut app = desktop.app();
    let first = app.appmenu();
    first.set_address(":1.7".to_owned(), "/MenuBar/1".to_owned());
    desktop.answer(&mut app);
    assert_eq!(desktop.menu(), Some(dbusmenu("/MenuBar/1")));

    // The object that a newer one took the place of has no say.
    let second = app.appmenu();
    second.set_address(":1.7".to_owned(), "/MenuBar/2".to_owned());
    first.release();
    desktop.answer(&mut app);
    assert_eq!(desktop.menu(), Some(dbusmenu("/MenuBar/2")));

    second.release();
    desktop.answer(&mut app);
    assert_eq!(desktop.menu(), None);
    assert_eq!(desktop.changes(), 3);
}

#[test]
fn a_gtk_app_leaves_out_its_menu_bar_and_names_it() {
    let mut desktop = Desktop::default();
    let mut app = desktop.app();
    let window = app.gtk_window();
    desktop.answer(&mut app);
    assert_eq!(app.capabilities(), Some(2));

    let text = |text: &str| Some(text.to_owned());
    let app_id = text("org.example.App");
    window.set_dbus_properties(
        app_id.clone(),
        None,
        text("/menus/menubar"),
        text("/window/1"),
        text("/app"),
        text(":1.7"),
    );
    desktop.answer(&mut app);
    let menu = GtkMenu {
        service: ":1.7".to_owned(),
        menu_bar: "/menus/menubar".to_owned(),
        window: text("/window/1"),
        application: text("/app"),
    };
    assert_eq!(desktop.menu(), Some(BusMenu::Gtk(menu)));

    // One without a menu bar has nothing to show.
    window.set_dbus_properties(app_id, None, None, None, None, text(":1.7"));
    desktop.answer(&mut app);
    assert_eq!(desktop.menu(), None);
}

#[test]
fn a_gtk_app_rings_the_bell() {
    let mut desktop = Desktop::default();
    let mut app = desktop.app();
    let window = app.gtk_window();
    app.ring(Some(&window));
    app.ring(None);
    desktop.answer(&mut app);
    assert_eq!(desktop.bells(), [true, false]);
}
