//! Cards, alerts and empty states.

use gpui::{Context, Div, ParentElement, Styled, Window, div, px};
use mcsapi_components_gpui::{
    Alert, AlertVariant, Button, ButtonVariant, Card, Empty, ErrorAlert, Measure, Tokens,
};

use super::{GalleryView, any, row, rows};
use crate::sample::Sample;

pub(super) fn card(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "Header and body",
            [any(div().w(px(360.0)).child(
                Card::new()
                    .title("Create project")
                    .description("Deploy your new project in one click.")
                    .child("Name and framework go here.")
                    .child(
                        div()
                            .flex()
                            .gap(Measure::space(8.0))
                            .child(Button::new("Deploy"))
                            .child(Button::new("Cancel").variant(ButtonVariant::Outline)),
                    ),
            ))],
        ),
        row(
            t,
            "Body only",
            [any(div()
                .w(px(360.0))
                .child(Card::new().child("A card with no header.")))],
        ),
    ])
}

pub(super) fn alert(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    let sized = |alert: Alert| any(div().w(px(480.0)).child(alert));
    rows([
        row(
            t,
            "Default",
            [sized(Alert::new("Heads up!").description(
                "You can add components to your app using the gallery.",
            ))],
        ),
        row(
            t,
            "Destructive",
            [sized(
                Alert::new("Error")
                    .description("Your session has expired. Please log in again.")
                    .variant(AlertVariant::Destructive),
            )],
        ),
        row(t, "Title only", [sized(Alert::new("Saved."))]),
    ])
}

pub(super) fn error_alert(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    let sized = |alert: ErrorAlert| any(div().w(px(480.0)).child(alert));
    rows([
        row(
            t,
            "Full report",
            [sized(
                ErrorAlert::new(&Sample::error())
                    .docs(Sample::docs())
                    .on_dismiss(|(), _, _| {}),
            )],
        ),
        row(
            t,
            "Message only",
            [sized(
                ErrorAlert::new(&mcsapi_ui::Error::msg("Not saved: no config directory"))
                    .docs(Sample::docs()),
            )],
        ),
    ])
}

pub(super) fn empty(
    _: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    rows([
        row(
            t,
            "With action",
            [any(div().w(px(420.0)).child(
                Empty::new("No projects yet")
                    .description("You haven't created any projects. Get started by creating one.")
                    .icon("📁")
                    .child(Button::new("Create project")),
            ))],
        ),
        row(
            t,
            "Text only",
            [any(div().w(px(420.0)).child(Empty::new("Nothing found")))],
        ),
    ])
}
