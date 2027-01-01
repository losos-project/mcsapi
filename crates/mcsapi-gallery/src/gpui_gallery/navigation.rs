//! Tabs, breadcrumbs, pages and tables.

use gpui::{Context, Div, ParentElement, Styled, Window, div, px};
use mcsapi_components_gpui::{
    Measure, Pagination, Table, Tabs, Tokens, breadcrumb, page_window, typography,
};

use super::{GalleryView, any, row, rows};

pub(super) fn tabs(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    const TABS: [&str; 3] = ["Account", "Password", "Notifications"];
    rows([
        row(
            t,
            "Interactive",
            [any(div()
                .flex()
                .flex_col()
                .gap(Measure::space(6.0))
                .child(Tabs::new("account", TABS, view.tab).on_change(cx.listener(
                    |this, index: &usize, _, cx| {
                        this.tab = *index;
                        cx.notify();
                    },
                )))
                .child(typography::muted(
                    t,
                    format!("Showing the {} tab.", TABS[view.tab]),
                )))],
        ),
        row(
            t,
            "Two tabs",
            [any(Tabs::new("code", ["Preview", "Code"], 1))],
        ),
    ])
}

pub(super) fn breadcrumbs(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    const PATH: [&str; 4] = ["Home", "Components", "Navigation", "Breadcrumb"];
    let status = match view.crumb {
        Some(index) => format!("Last clicked: {}", PATH[index]),
        None => "Click a link.".to_owned(),
    };
    rows([
        row(
            t,
            "Interactive",
            [any(div()
                .flex()
                .flex_col()
                .gap(Measure::space(6.0))
                .child(breadcrumb(
                    "path",
                    PATH,
                    t,
                    cx.listener(|this, index: &usize, _, cx| {
                        this.crumb = Some(*index);
                        cx.notify();
                    }),
                ))
                .child(typography::muted(t, status)))],
        ),
        row(
            t,
            "Single item",
            [any(breadcrumb("home", ["Home"], t, |_, _, _| {}))],
        ),
    ])
}

pub(super) fn pagination(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    let window: Vec<String> = page_window(view.long, 20)
        .map(|page| page.map_or("…".to_owned(), |page| (page + 1).to_string()))
        .collect();
    rows([
        row(
            t,
            "5 pages",
            [any(Pagination::new("short", view.short, 5).on_change(
                cx.listener(|this, page: &usize, _, cx| {
                    this.short = *page;
                    cx.notify();
                }),
            ))],
        ),
        row(
            t,
            "20 pages",
            [any(div()
                .flex()
                .flex_col()
                .gap(Measure::space(6.0))
                .child(
                    Pagination::new("long", view.long, 20).on_change(cx.listener(
                        |this, page: &usize, _, cx| {
                            this.long = *page;
                            cx.notify();
                        },
                    )),
                )
                .child(typography::muted(
                    t,
                    format!("page_window: {}", window.join(" ")),
                )))],
        ),
    ])
}

pub(super) fn table(
    _: &mut GalleryView,
    _: &Tokens,
    _: &mut Window,
    _: &mut Context<GalleryView>,
) -> Div {
    div().w(px(560.0)).child(
        Table::new(
            ["Invoice", "Status", "Method", "Amount"],
            [
                ["INV001", "Paid", "Credit Card", "$250.00"],
                ["INV002", "Pending", "PayPal", "$150.00"],
                ["INV003", "Unpaid", "Bank Transfer", "$350.00"],
                ["INV004", "Paid", "Credit Card", "$450.00"],
            ],
        )
        .caption("A list of your recent invoices."),
    )
}
