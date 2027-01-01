use super::*;

#[test]
fn a_window_can_stand_in_for_several_displays() {
    let displays = Nested::parse("1600x900, 1280x1024,rubbish");
    assert_eq!(displays.len(), 2);
    assert_eq!(displays[1].connector(), "Virtual-2");
    let sizes: Vec<_> = displays[1].modes().iter().map(|mode| mode.size()).collect();
    assert_eq!(
        sizes,
        [(1280, 1024), (1280, 1024), (1280, 720), (1024, 768)]
    );
    assert_eq!(Nested::parse("").len(), 0);
}
