//! Controls that are on or off.

use gpui::{Context, Div, Window};
use mcsapi_components_gpui::{Checkbox, Switch, Toggle, Tokens};

use super::{GalleryView, any, row, rows};

pub(super) fn toggle(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Interactive",
            [
                any(
                    Toggle::new("B", view.text_style.bold).on_toggle(cx.listener(
                        |this, on: &bool, _, cx| {
                            this.text_style.bold = *on;
                            cx.notify();
                        },
                    )),
                ),
                any(
                    Toggle::new("I", view.text_style.italic).on_toggle(cx.listener(
                        |this, on: &bool, _, cx| {
                            this.text_style.italic = *on;
                            cx.notify();
                        },
                    )),
                ),
                any(
                    Toggle::new("U", view.text_style.underline).on_toggle(cx.listener(
                        |this, on: &bool, _, cx| {
                            this.text_style.underline = *on;
                            cx.notify();
                        },
                    )),
                ),
            ],
        ),
        row(
            t,
            "States",
            [any(Toggle::new("Off", false)), any(Toggle::new("On", true))],
        ),
        row(
            t,
            "Disabled",
            [
                any(Toggle::new("Off", false).id("off-disabled").enabled(false)),
                any(Toggle::new("On", true).id("on-disabled").enabled(false)),
            ],
        ),
    ])
}

pub(super) fn checkbox(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Interactive",
            [
                any(Checkbox::new("terms", view.agreed.terms)
                    .label("Accept terms and conditions")
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.agreed.terms = *on;
                        cx.notify();
                    }))),
                any(Checkbox::new("updates", view.agreed.updates)
                    .label("Email me about updates")
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.agreed.updates = *on;
                        cx.notify();
                    }))),
            ],
        ),
        row(
            t,
            "States",
            [
                any(Checkbox::new("unchecked", false).label("Unchecked")),
                any(Checkbox::new("checked", true).label("Checked")),
                any(Checkbox::new("bare", true)),
            ],
        ),
        row(
            t,
            "Disabled",
            [
                any(Checkbox::new("off", false)
                    .label("Unchecked")
                    .enabled(false)),
                any(Checkbox::new("on", true).label("Checked").enabled(false)),
            ],
        ),
    ])
}

pub(super) fn switch(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Interactive",
            [
                any(Switch::new("airplane", view.network.airplane)
                    .label("Airplane mode")
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.network.airplane = *on;
                        cx.notify();
                    }))),
                any(Switch::new("wifi", view.network.wifi)
                    .label("Wi-Fi")
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.network.wifi = *on;
                        cx.notify();
                    }))),
            ],
        ),
        row(
            t,
            "States",
            [
                any(Switch::new("off", false).label("Off")),
                any(Switch::new("on", true).label("On")),
                any(Switch::new("bare", true)),
            ],
        ),
        row(
            t,
            "Disabled",
            [
                any(Switch::new("off-disabled", false)
                    .label("Off")
                    .enabled(false)),
                any(Switch::new("on-disabled", true).label("On").enabled(false)),
            ],
        ),
    ])
}
