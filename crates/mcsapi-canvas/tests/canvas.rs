//! What a canvas does from frame to frame.

use mcsapi_canvas::{
    Button, Canvas, Color32, Event, Filter, Id, Image, Input, Order, Pos2, Rect, RectShape, Shape,
    TextureChange, Touch, Vec2, accesskit::Role,
};

/// A canvas with a clock.
#[derive(Default)]
struct Screen {
    canvas: Canvas,
    time: f64,
}

impl Screen {
    const UNDER: Rect = Rect {
        min: Pos2::new(0.0, 0.0),
        max: Pos2::new(100.0, 100.0),
    };
    const OVER: Rect = Rect {
        min: Pos2::new(50.0, 50.0),
        max: Pos2::new(150.0, 150.0),
    };

    fn input(&mut self, events: Vec<Event>) -> Input {
        self.time += 0.016;
        Input {
            screen: Rect::from_min_size(Pos2::ZERO, Vec2::splat(200.0)),
            time: self.time,
            events,
            ..Input::default()
        }
    }

    /// A frame with two overlapping zones, and what the pointer does to each.
    fn touch(&mut self, events: Vec<Event>) -> [Touch; 2] {
        let input = self.input(events);
        let mut touches = [Touch::default(); 2];
        self.canvas.run(input, |canvas| {
            touches = [
                // The upper one asks first: the layer counts, not the order.
                canvas.sense(Id::new("over"), Order::Middle, Self::OVER),
                canvas.sense(Id::new("under"), Order::Background, Self::UNDER),
            ];
        });
        touches
    }

    fn button(at: Pos2, pressed: bool, time_ms: u32) -> Event {
        Event::Button {
            at,
            button: Button::Left,
            pressed,
            time_ms,
        }
    }
}

#[test]
fn the_pointer_is_only_on_what_is_on_top() {
    let mut screen = Screen::default();
    let both = Pos2::new(75.0, 75.0);
    screen.touch(Vec::new());
    let [over, under] = screen.touch(vec![Event::Moved(both)]);
    assert!(over.over && !under.over);
    assert!(screen.canvas.wants_pointer(both));
    let [over, under] = screen.touch(vec![Event::Moved(Pos2::new(10.0, 10.0))]);
    assert!(!over.over && under.over);
    assert!(!screen.canvas.wants_pointer(Pos2::new(10.0, 10.0)));
    let [over, under] = screen.touch(vec![Event::Left]);
    assert!(!over.over && !under.over);
}

#[test]
fn a_click_may_start_and_end_between_two_frames() {
    let mut screen = Screen::default();
    let at = Pos2::new(75.0, 75.0);
    screen.touch(Vec::new());
    let click = vec![Screen::button(at, true, 5), Screen::button(at, false, 90)];
    let [over, under] = screen.touch(click);
    assert!(over.clicked && !under.clicked);
    assert!(!screen.touch(Vec::new())[0].clicked);
}

#[test]
fn a_long_press_and_a_drag_are_no_clicks() {
    let mut screen = Screen::default();
    let at = Pos2::new(75.0, 75.0);
    screen.touch(Vec::new());
    assert!(screen.touch(vec![Screen::button(at, true, 5)])[0].held);
    assert!(!screen.touch(vec![Screen::button(at, false, 2000)])[0].clicked);
    screen.touch(vec![Screen::button(at, true, 3000)]);
    let away = at + Vec2::splat(20.0);
    screen.touch(vec![Event::Moved(away), Event::Moved(at)]);
    let [over, _] = screen.touch(vec![Screen::button(at, false, 3100)]);
    assert!(over.over && !over.clicked);
}

#[test]
fn a_screen_reader_clicks_by_name() {
    let mut screen = Screen::default();
    let id = Id::new("under");
    let input = screen.input(Vec::new());
    let drawn = screen.canvas.run(input, |canvas| {
        canvas.name(id, Screen::UNDER, Role::Button, "Lower");
    });
    let [_, (node, button)] = drawn.access.nodes.as_slice() else {
        panic!("a root and a button");
    };
    assert_eq!(button.label(), Some("Lower"));
    let click = Event::Clicked(Id::from_value(node.0));
    assert!(screen.touch(vec![click])[1].clicked);
}

#[test]
fn layers_are_painted_bottom_to_top() {
    let mut screen = Screen::default();
    let input = screen.input(Vec::new());
    let colors = [Color32::WHITE, Color32::BLACK, Color32::from_rgb(1, 2, 3)];
    let drawn = screen.canvas.run(input, |canvas| {
        for (order, color) in [Order::Top, Order::Background, Order::Middle]
            .into_iter()
            .zip(colors)
        {
            canvas.painter(order).rect_filled(Screen::UNDER, 0.0, color);
        }
    });
    let fills = drawn.shapes.iter().map(|shape| match &shape.what {
        Shape::Rect(RectShape { fill, .. }) => *fill,
        other => panic!("{other:?} is no box"),
    });
    assert!(fills.eq([colors[1], colors[2], colors[0]]));
    assert_eq!(drawn.meshes().len(), 3);
}

#[test]
fn a_picture_goes_with_its_handle() {
    let mut screen = Screen::default();
    let image = Image::new([1, 1], vec![255; 4]).expect("one pixel");
    let handle = screen.canvas.load_texture(image, Filter::Smooth);
    let id = handle.id();
    let input = screen.input(Vec::new());
    let first = screen.canvas.run(input, |_| {}).textures;
    assert!(matches!(first.as_slice(), [TextureChange::Set { id: set, .. }] if *set == id));
    drop(handle);
    let input = screen.input(Vec::new());
    let then = screen.canvas.run(input, |_| {}).textures;
    assert_eq!(then, [TextureChange::Free(id)]);
}

#[test]
fn a_step_is_one_frame_long_when_things_start_to_move() {
    let mut screen = Screen::default();
    let mut step = |rest: f64, again: bool| {
        screen.time += rest;
        let input = screen.input(Vec::new());
        let mut step = 0.0;
        screen.canvas.run(input, |canvas| {
            step = canvas.frame().step;
            if again {
                canvas.request_repaint();
            }
        });
        step
    };
    assert!((step(0.0, false) - 1.0 / 60.0).abs() < 1e-6);
    assert!((step(9.0, true) - 1.0 / 60.0).abs() < 1e-6);
    assert!((step(0.1, false) - 0.116).abs() < 1e-3);
    // Painted in parts: what moves in the second moves as far.
    assert!((step(-0.016, true) - 0.116).abs() < 1e-3);
    assert!((step(0.1, false) - 0.116).abs() < 1e-3);
}
