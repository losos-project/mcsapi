//! How long an [`Osd`] is up, in GPUI's test platform.

#![cfg(feature = "gpui")]

use gpui::{Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div, px};
use mcsapi_components_gpui::{Osd, OsdHost};

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().relative().size(px(600.0)).child(OsdHost)
    }
}

#[gpui::test]
fn a_display_stays_its_time_after_the_last_key(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Page);
    cx.run_until_parked();
    assert!(!cx.update(|_, cx| OsdHost::is_up(cx)));

    let most = Osd::STAYS.mul_f32(0.75);
    for level in [0.4, 0.5] {
        // The second key comes before the first one's time is up.
        cx.update(|_, cx| OsdHost::show(cx, move |_| Osd::new("Volume").level(level)));
        cx.run_until_parked();
        cx.executor().advance_clock(most);
        cx.run_until_parked();
        assert!(cx.update(|_, cx| OsdHost::is_up(cx)));
    }
    cx.executor().advance_clock(most);
    cx.run_until_parked();
    assert!(!cx.update(|_, cx| OsdHost::is_up(cx)));
}
