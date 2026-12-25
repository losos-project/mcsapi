use smithay::{
    backend::renderer::element::{
        Kind,
        solid::{SolidColorBuffer, SolidColorRenderElement},
    },
    desktop::WindowSurfaceType,
};

use super::*;
use crate::host::testing::{App, Session, Shown};

/// Where the shell put the window: 200 by 100 at (300, 200).
struct Placed {
    session: Session,
    bounds: Bounds,
}

impl Placed {
    /// Whether the client gets a click at a point of the screen, and whether
    /// it has a surface there at all.
    fn at(&self, x: i32, y: i32) -> (bool, bool) {
        let window = &self.session.compositor.windows[0];
        let origin = self.bounds.0.loc - window.geometry().loc;
        let point = Point::from((x, y)).to_f64();
        let there = window.surface_under(point - origin.to_f64(), WindowSurfaceType::ALL);
        let taken = self.bounds.surface_under(window, origin, point);
        (taken.is_some(), there.is_some())
    }

    /// Shows a window of `size` there, and what `more` adds to it.
    fn window(size: (i32, i32), more: impl FnOnce(&mut App, &mut Session, Shown)) -> Self {
        let (mut session, mut app) = Session::with_app();
        let shown = app.window(&mut session, size);
        more(&mut app, &mut session, shown);
        let bounds = Bounds(Rectangle::new((300, 200).into(), (200, 100).into()));
        Self { session, bounds }
    }
}

#[test]
fn a_buffer_larger_than_the_window_takes_no_clicks_outside_it() {
    let placed = Placed::window((1000, 800), |_, _, _| ());
    assert_eq!(placed.at(300, 200), (true, true));
    assert_eq!(placed.at(499, 299), (true, true));
    assert_eq!(placed.at(500, 250), (false, true));
    assert_eq!(placed.at(400, 300), (false, true));
}

#[test]
fn a_subsurface_outside_the_window_takes_no_clicks() {
    let placed = Placed::window((200, 100), |app, session, window| {
        app.subsurface(session, window, (150, 0), (300, 50));
    });
    assert_eq!(placed.at(480, 210), (true, true));
    assert_eq!(placed.at(600, 210), (false, true));
}

#[test]
fn a_popup_takes_clicks_outside_its_window() {
    let placed = Placed::window((200, 100), |app, session, window| {
        app.popup(session, window, (10, 90), (80, 300));
    });
    assert_eq!(placed.at(320, 500), (true, true));
    assert_eq!(placed.at(290, 500), (false, false));
}

#[test]
fn what_a_client_draws_is_cut_to_the_window() {
    let bounds = Bounds(Rectangle::new((300, 200).into(), (200, 100).into()));
    let drawn = |x, y, w, h| {
        let buffer = SolidColorBuffer::new((w, h), [1.0; 4]);
        let element =
            SolidColorRenderElement::from_buffer(&buffer, (x, y), 1.0, 1.0, Kind::Unspecified);
        Some(bounds.crop(element)?.geometry(1.0.into()))
    };
    let whole = bounds.0.to_physical(1);
    // Exactly the window, and more than the screen.
    assert_eq!(drawn(300, 200, 200, 100), Some(whole));
    assert_eq!(drawn(0, 0, 1920, 1080), Some(whole));
    let corner = Rectangle::new((450, 250).into(), (50, 50).into());
    assert_eq!(drawn(450, 250, 400, 400), Some(corner));
    assert_eq!(drawn(500, 200, 50, 50), None);
}

#[test]
fn a_pointer_hint_ends_up_on_the_window() {
    let bounds = Bounds(Rectangle::new((300, 200).into(), (200, 100).into()));
    let nearest = |x, y| bounds.nearest((x, y).into()).unwrap();
    assert_eq!(nearest(350.5, 220.25), (350.5, 220.25).into());
    assert_eq!(nearest(-9000.0, 210.0), (300.0, 210.0).into());
    let far = nearest(9000.0, 9000.0);
    assert_eq!(far, (499.0, 299.0).into());
    assert!(bounds.contains(far));
    assert_eq!(Bounds(Rectangle::default()).nearest(far), None);
}
