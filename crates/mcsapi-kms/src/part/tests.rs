use super::*;

#[test]
fn a_part_of_the_screen_is_found_from_the_bottom() {
    // The right one of two displays, 1080 high beside one of 1440.
    let area = Rectangle::new((2560, 100).into(), (1920, 1080).into());
    assert_eq!(
        Part(area).in_texture((4480, 1440).into()),
        Rectangle::new((2560, 260).into(), (1920, 1080).into())
    );
}

#[test]
fn a_frame_fits_a_display_of_another_shape() {
    let fit = |frame: (i32, i32), screen: (i32, i32)| {
        Part(Rectangle::from_size(frame.into())).fit(screen.into())
    };
    // The same shape fills it.
    assert_eq!(
        fit((1920, 1080), (1280, 720)),
        Rectangle::new((0, 0).into(), (1280, 720).into())
    );
    // 16:9 on 4:3: bars above and below.
    assert_eq!(
        fit((1920, 1080), (1024, 768)),
        Rectangle::new((0, 96).into(), (1024, 576).into())
    );
    // 4:3 on 16:9: bars at the sides.
    assert_eq!(
        fit((1024, 768), (1920, 1080)),
        Rectangle::new((240, 0).into(), (1440, 1080).into())
    );
}
