//! The page: a bar with the theme, the sidebar and the specimens shown.

use gpui::{
    Context, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px,
};
use mcsapi_components_gpui::{
    Badge, BadgeVariant, Empty, Measure, OsdHost, ScrollArea, Select, Toaster, Tokens, typography,
};

use super::{GalleryView, RENDERERS};
use crate::{PRESETS, Specimen, find, specimens};

impl GalleryView {
    fn specimen(
        &mut self,
        specimen: &'static Specimen,
        t: &Tokens,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let render = RENDERERS
            .iter()
            .find(|(name, _)| *name == specimen.name)
            .map(|(_, render)| *render);
        div()
            .id(specimen.name)
            .flex()
            .flex_col()
            .gap(Measure::space(4.0))
            .p(Measure::space(16.0))
            .bg(t.card)
            .border_1()
            .border_color(t.border)
            .rounded(t.card_radius())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Measure::space(8.0))
                    .child(
                        div()
                            .text_size(Measure::text(16.0))
                            .font_weight(FontWeight::MEDIUM)
                            .child(specimen.name),
                    )
                    .child(Badge::new(specimen.source).variant(BadgeVariant::Outline)),
            )
            .child(typography::muted(t, specimen.summary))
            .child(
                div().flex().flex_wrap().gap(Measure::space(6.0)).children(
                    specimen
                        .api
                        .iter()
                        .map(|item| typography::inline_code(t, *item)),
                ),
            )
            .child(div().h(px(12.0)))
            .children(render.map(|render| render(self, t, window, cx)))
    }
}

impl Render for GalleryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let query = self.search.read(cx).text().to_owned();
        let shown: Vec<&'static Specimen> = match self.selected.and_then(find) {
            Some(specimen) => vec![specimen],
            None => specimens().filter(|s| s.matches(&query)).collect(),
        };
        let names = PRESETS.map(|preset| preset.name);
        // A top bar over the page, like the web interface's.
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(Measure::space(12.0))
            .px(Measure::space(16.0))
            .py(Measure::space(10.0))
            .bg(t.field)
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .text_size(Measure::text(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("mcsapi widget gallery"),
            )
            .child(
                Badge::new(format!("{} widgets", specimens().count()))
                    .variant(BadgeVariant::Outline),
            )
            .child(div().flex_1())
            .child(typography::muted(&t, "Theme"))
            .child(
                Select::new("theme", names, Some(self.preset))
                    .width(140.0)
                    .on_change(cx.listener(|this, preset: &Option<usize>, _, cx| {
                        this.preset = preset.unwrap_or(0);
                        this.install_theme(cx);
                        cx.notify();
                    })),
            );
        let sidebar = self.sidebar(&t, cx);
        let mut content = ScrollArea::down("content")
            .gap(Measure::space(16.0))
            .pr(Measure::space(8.0));
        if shown.is_empty() {
            content = content.child(
                Empty::new("No widgets match")
                    .description("Try another name, or clear the search."),
            );
        }
        for specimen in shown {
            content = content.child(self.specimen(specimen, &t, window, cx));
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.background)
            .text_color(t.foreground)
            .text_size(Measure::text(14.0))
            .line_height(Measure::leading())
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .p(Measure::space(16.0))
                    .child(sidebar)
                    .child(div().w(px(24.0)))
                    .child(content),
            )
            .child(Toaster)
            .child(OsdHost)
    }
}
