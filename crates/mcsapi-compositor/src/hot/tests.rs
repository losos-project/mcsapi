//! What the wrapper must pass on to the shell inside it.

use std::time::Duration;

use mcsapi::WindowId;

use super::Hot;
use mcsapi_shell::{Blur, Hold, OutputTiming, Placement, Shell, WindowPictures};

#[derive(Default)]
struct TestShell {
    blurs: Vec<Blur>,
    interval: Duration,
    pub(super) pictures: Option<WindowPictures>,
}

impl Shell for TestShell {
    fn map_window(&mut self, _: &str, _: &str) -> WindowId {
        WindowId::new(1).unwrap()
    }

    fn unmap_window(&mut self, _: WindowId) {}

    fn set_output(&mut self, _: (i32, i32)) {}

    fn focused(&self) -> Option<WindowId> {
        None
    }

    fn placements(&self) -> Vec<Placement> {
        Vec::new()
    }

    fn blur_regions(&self) -> Vec<Blur> {
        self.blurs.clone()
    }

    fn hold_press(&mut self, from: (i32, i32), to: (i32, i32)) -> Hold {
        if from == to { Hold::Wait } else { Hold::Take }
    }

    fn frame_interval(&self, timing: &OutputTiming) -> Duration {
        self.interval.max(timing.refresh_interval())
    }

    fn wants_window_pictures(&self) -> bool {
        true
    }

    fn window_pictures(&mut self, pictures: Option<WindowPictures>) {
        self.pictures = pictures;
    }
}

#[test]
fn forwards_blur_and_frame_interval() {
    let mut shell = Hot(TestShell {
        blurs: vec![Blur {
            area: mcsapi::Geometry::new((10, 20).into(), (420, 56).into()),
            corner_radius: 12,
            strength: 3,
        }],
        interval: Duration::from_millis(33),
        pictures: None,
    });
    assert_eq!(shell.blur_regions(), shell.blurs);
    let timing = OutputTiming::default();
    assert_eq!(shell.frame_interval(&timing), shell.interval);

    shell.blurs.clear();
    shell.interval = Duration::ZERO;
    assert_eq!(shell.blur_regions(), []);
    assert_eq!(shell.frame_interval(&timing), timing.refresh_interval());
}

#[test]
fn forwards_held_presses() {
    let mut shell = Hot(TestShell::default());
    assert_eq!(shell.hold_press((0, 9), (0, 9)), Hold::Wait);
    assert_eq!(shell.hold_press((0, 9), (30, 9)), Hold::Take);
}

#[test]
fn forwards_window_pictures() {
    let mut shell = Hot(TestShell::default());
    assert!(shell.wants_window_pictures());
    let pictures = WindowPictures {
        texture: mcsapi_canvas::TextureId::unique(),
        size: mcsapi_canvas::Vec2::ZERO,
    };
    shell.window_pictures(Some(pictures));
    assert_eq!(shell.pictures, Some(pictures));
}
