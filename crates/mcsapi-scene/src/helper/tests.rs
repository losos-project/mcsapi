use mcsapi_canvas::{Clipped, Color32, Mesh, Pos2, Rect, Vec2};

use super::*;

/// A card to draw on, for which the processor stands in.
struct Card {
    renderer: GlesRenderer,
    gl: Gl,
}

impl Card {
    /// None where EGL has nothing to draw with.
    fn open() -> Option<Self> {
        let mut renderer = mcsapi_gl::Llvmpipe::open()
            .inspect_err(|error| eprintln!("not checked: {error}"))
            .ok()?;
        let gl = Gl::load(&mut renderer).unwrap();
        Some(Self { renderer, gl })
    }

    /// What `pass` looks like over grey, with the part of it that `helper`
    /// draws, if there is one.
    fn shows(&mut self, mut pass: Pass, helper: Option<(&mut Helper, Duration)>) -> Vec<u8> {
        let (screen, clip) = ([64, 48], Rectangle::from_size((64, 48).into()));
        let mut shares = Shares::default();
        shares.drew(Duration::ZERO, Duration::from_secs(1));
        let drawn = helper.map(|(helper, spare)| {
            let passes = &mut [&mut pass];
            let drawn = helper.draw(passes, (screen, clip), &shares, spare);
            (drawn.unwrap().expect("a layer"), helper)
        });
        let gl = self.gl.outside_frame(&mut self.renderer).unwrap();
        let mut painter = Painter::new(&gl).unwrap();
        if let Some((drawn, helper)) = drawn {
            helper.show(&gl, &mut painter, &drawn, &mut shares).unwrap();
        }
        let canvas = Texture::opaque(&gl, screen, Edge::Clamp).unwrap();
        let framebuffer = Framebuffer::new(&gl).unwrap();
        gl.draw_into(framebuffer.target());
        gl.draw_into_texture(canvas, (64, 48).into());
        gl.clear(clip);
        let under = Triangles::boxes(&[(0.0, 0.0, 64.0, 48.0, Color32::from_gray(90))]);
        painter.draw(&gl, screen, &under).unwrap();
        painter.draw(&gl, screen, &pass).unwrap();
        gl.read_pixels(screen).unwrap()
    }
}

struct Triangles;

impl Triangles {
    /// A pass of boxes, each from its left, top, width and height.
    fn boxes(boxes: &[(f32, f32, f32, f32, Color32)]) -> Pass {
        let meshes = boxes.iter().map(|&(x, y, w, h, color)| {
            let mut what = Mesh::default();
            let place = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h));
            let corners = [place.min, place.right_top(), place.left_bottom(), place.max];
            let [a, b, c, d] = corners.map(|at| what.colored_vertex(at, color));
            what.add_triangle(a, b, c);
            what.add_triangle(b, c, d);
            Clipped { clip: place, what }
        });
        Pass(meshes.collect())
    }

    /// See-through and opaque boxes over one another, off the middle.
    fn panel() -> Pass {
        Self::boxes(&[
            (
                4.0,
                2.0,
                40.0,
                20.0,
                Color32::from_rgba_unmultiplied(200, 40, 10, 130),
            ),
            (
                10.0,
                8.0,
                50.0,
                10.0,
                Color32::from_rgba_unmultiplied(0, 90, 250, 200),
            ),
            (12.0, 10.0, 4.0, 30.0, Color32::WHITE),
        ])
    }
}

#[test]
fn a_layer_looks_the_same_whoever_drew_it() {
    let (Some(mut card), Ok(mut helper)) = (Card::open(), Helper::open()) else {
        return;
    };
    let alone = card.shows(Triangles::panel(), None);
    assert!(
        alone.chunks(4).any(|pixel| pixel != &alone[..4]),
        "a picture"
    );
    // Enough for all of it, and for its upper rows, by what it takes at first.
    for spare in [Duration::from_secs(1), Duration::from_micros(8)] {
        let both = card.shows(Triangles::panel(), Some((&mut helper, spare)));
        let most = alone.iter().zip(&both).map(|(a, b)| a.abs_diff(*b)).max();
        assert!(most <= Some(1), "{most:?}");
    }
}

#[test]
fn what_the_helper_cannot_draw_stays_where_it_is() {
    let mut pass = Triangles::panel();
    let unknown = TextureId::unique();
    pass.0[1].what.texture = Some(unknown);
    let screen = Rectangle::from_size((64, 48).into());
    let known = |mesh: &Mesh| mesh.texture.is_none();
    let parts = Part::of(&pass, screen, known);
    assert_eq!(parts.len(), 2, "one below it and one above");
    let picture = TextureId::unique();
    let taken = parts[0].replace(&mut pass, picture);
    assert_eq!(taken.0.len(), 1);
    let textures: Vec<_> = pass.0.iter().map(|mesh| mesh.what.texture).collect();
    assert_eq!(textures, [Some(picture), Some(unknown), None]);
}

#[test]
fn meshes_on_one_another_are_one_layer() {
    let pass = Triangles::panel();
    let clip = Rectangle::new((0, 0).into(), (30, 30).into());
    let parts = Part::of(&pass, clip, |_| true);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].size(), [26, 28]);
    let nowhere = Rectangle::new((62, 40).into(), (2, 2).into());
    assert_eq!(Part::of(&pass, nowhere, |_| true), []);
}

#[test]
fn the_layers_that_shares_names_are_the_ones_drawn() {
    let Ok(mut helper) = Helper::open() else {
        return;
    };
    let mut small = Triangles::boxes(&[(8.0, 8.0, 4.0, 4.0, Color32::WHITE)]);
    let large = [(0.0, 0.0, 64.0, 48.0, Color32::WHITE)];
    let (mut below, mut above) = (Triangles::boxes(&large), Triangles::boxes(&large));
    let place = ([64, 48], Rectangle::from_size((64, 48).into()));
    let mut shares = Shares::default();
    shares.drew(Duration::ZERO, Duration::from_secs(1));
    // Enough for a thousand pixels, by what it takes at first.
    let spare = Duration::from_micros(4);
    let passes = &mut [&mut below, &mut small, &mut above];
    let drawn = helper.draw(passes, place, &shares, spare).unwrap().unwrap();
    assert_eq!(drawn.layers.len(), 1);
    assert_eq!(drawn.layers[0].0, [4, 4]);
    assert!(small.0[0].what.texture.is_some());
    assert!(below.0[0].what.texture.is_none() && above.0[0].what.texture.is_none());
}

#[test]
fn the_card_keeps_what_is_not_taken_of_a_layer() {
    let mut pass = Triangles::panel();
    let all = Rectangle::from_size((64, 48).into());
    let part = Part::of(&pass, all, |_| true).remove(0);
    let width = u64::from(part.size()[0]);
    assert_eq!(part.clone().first(width * 31), None);
    let strip = part.first(width * 35).unwrap();
    assert_eq!(strip.size()[1], 32);
    assert_eq!(strip.replace(&mut pass, TextureId::unique()).0.len(), 3);
    let (picture, rest) = pass.0.split_first().unwrap();
    assert_eq!(rest.len(), 3);
    assert!(
        rest.iter()
            .all(|mesh| mesh.clip.min.y >= picture.clip.max.y)
    );
}
