//! Controls that pick one of several, or a value from a range.

use gpui::{Context, Div, Window};
use mcsapi_components_gpui::{RadioGroup, Select, Slider, ToggleGroup, Tokens};

use super::{GalleryView, any, row, rows};

const FRUITS: [&str; 5] = ["Apple", "Banana", "Blueberry", "Grapes", "Pineapple"];

const TIMEZONES: [&str; 4] = ["UTC", "Europe/London", "Europe/Prague", "America/New_York"];

pub(super) fn toggle_group(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Text alignment",
            [any(ToggleGroup::new(
                "align",
                ["Left", "Center", "Right"],
                view.align,
            )
            .on_select(cx.listener(
                |this, selected: &Option<usize>, _, cx| {
                    this.align = *selected;
                    cx.notify();
                },
            )))],
        ),
        row(
            t,
            "Preselected",
            [any(ToggleGroup::new(
                "view",
                ["List", "Grid", "Columns"],
                view.view,
            )
            .on_select(cx.listener(
                |this, selected: &Option<usize>, _, cx| {
                    this.view = *selected;
                    cx.notify();
                },
            )))],
        ),
        row(
            t,
            "Disabled",
            [any(ToggleGroup::new(
                "range",
                ["Day", "Week", "Month"],
                Some(0),
            )
            .enabled(false))],
        ),
    ])
}

pub(super) fn radio_group(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Interactive",
            [any(RadioGroup::new(
                "density",
                ["Default", "Comfortable", "Compact"],
                view.density,
            )
            .on_change(cx.listener(|this, index: &usize, _, cx| {
                this.density = *index;
                cx.notify();
            })))],
        ),
        row(
            t,
            "Disabled",
            [any(
                RadioGroup::new("disabled", ["Yes", "No"], 0).enabled(false)
            )],
        ),
    ])
}

pub(super) fn slider(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Continuous",
            [
                any(Slider::new("volume", view.volume, 0.0..=1.0)
                    .width(240.0)
                    .on_change(cx.listener(|this, value: &f32, _, cx| {
                        this.volume = *value;
                        cx.notify();
                    }))),
                any(format!("{:.0}%", view.volume * 100.0)),
            ],
        ),
        row(
            t,
            "Stepped by 10",
            [
                any(Slider::new("step", view.step, 0.0..=100.0)
                    .step(10.0)
                    .width(240.0)
                    .on_change(cx.listener(|this, value: &f32, _, cx| {
                        this.step = *value;
                        cx.notify();
                    }))),
                any(format!("{:.0}", view.step)),
            ],
        ),
        row(
            t,
            "Disabled",
            [any(Slider::new("disabled", 0.3, 0.0..=1.0)
                .width(240.0)
                .enabled(false))],
        ),
    ])
}

pub(super) fn select(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Placeholder",
            [any(Select::new("fruit", FRUITS, view.fruit)
                .placeholder("Select a fruit")
                .on_change(cx.listener(
                    |this, index: &Option<usize>, _, cx| {
                        this.fruit = *index;
                        cx.notify();
                    },
                )))],
        ),
        row(
            t,
            "Selected",
            [any(Select::new("timezone", TIMEZONES, view.timezone)
                .width(220.0)
                .on_change(cx.listener(
                    |this, index: &Option<usize>, _, cx| {
                        this.timezone = *index;
                        cx.notify();
                    },
                )))],
        ),
        row(
            t,
            "Disabled",
            [any(Select::new("disabled", FRUITS, Some(0)).enabled(false))],
        ),
    ])
}
