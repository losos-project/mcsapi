//! What the gallery starts with, and its theme.

use gpui::{App, Context, Entity, Window, prelude::*};
use mcsapi_components_gpui::{TextInput, Tokens};
use mcsapi_ui::theme::Theme;

use super::{Agreed, GalleryView, Network, Options, TextStyle, shell::sample_desktop};
use crate::{PRESETS, find};

fn text(
    cx: &mut Context<GalleryView>,
    build: impl FnOnce(TextInput) -> TextInput,
) -> Entity<TextInput> {
    let input = cx.new(|cx| build(TextInput::new(cx)));
    cx.observe(&input, |_, _, cx| cx.notify()).detach();
    input
}

impl GalleryView {
    pub(super) fn new(options: &Options, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let preset = options
            .preset
            .as_deref()
            .and_then(|name| {
                PRESETS
                    .iter()
                    .position(|preset| preset.name.eq_ignore_ascii_case(name))
            })
            .unwrap_or(0);
        let search_text = options.search.clone().unwrap_or_default();
        let read_only = text(cx, |input| input.with_text("Read only"));
        read_only.update(cx, |input, _| input.set_disabled(true));
        let read_only_area = text(cx, |input| input.multiline(true).with_text("Read only"));
        read_only_area.update(cx, |input, _| input.set_disabled(true));
        let view = Self {
            preset,
            compact: options.compact,
            selected: options.selected.as_deref().and_then(find).map(|s| s.name),
            search: text(cx, |input| {
                input.placeholder("Search widgets").with_text(search_text)
            }),
            text_style: TextStyle::default(),
            align: None,
            view: Some(1),
            name: text(cx, |input| input.placeholder("Your name")),
            password: text(cx, |input| {
                input.masked(true).placeholder("Type a password")
            }),
            read_only,
            message: text(cx, |input| {
                input.multiline(true).placeholder("Type your message here.")
            }),
            read_only_area,
            email: text(cx, |input| input.placeholder("m@example.com")),
            agreed: Agreed {
                terms: false,
                updates: true,
            },
            network: Network {
                airplane: false,
                wifi: true,
            },
            density: 1,
            volume: 0.6,
            step: 40.0,
            fruit: None,
            timezone: Some(2),
            tab: 0,
            crumb: None,
            short: 0,
            long: 0,
            open_dialog: None,
            profile_name: text(cx, |input| input.with_text("Pedro Duarte")),
            answer: None,
            desktop: sample_desktop(4),
        };
        view.install_theme(cx);
        view
    }

    pub(super) fn theme(&self) -> Theme {
        let theme = PRESETS[self.preset].theme();
        if self.compact { theme.compact() } else { theme }
    }

    pub(super) fn install_theme(&self, cx: &mut App) {
        Tokens::from_spec(&self.theme()).install(cx);
    }
}
