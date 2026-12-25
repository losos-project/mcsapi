//! The component gallery preview of [`Table`].

use super::Table;
use crate::{
    AnyElement, App, Button, ButtonCommon as _, ButtonStyle, Color, Component, ComponentScope,
    FixedWidth as _, Indicator, IntoElement, ParentElement, Styled, Window,
    example_group_with_title, px, single_example, v_flex,
};

impl Component for Table {
    fn scope() -> ComponentScope {
        ComponentScope::Layout
    }

    fn description() -> &'static str {
        "A table component for displaying data in rows and columns with optional styling."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        v_flex()
            .gap_6()
            .children(vec![
                example_group_with_title(
                    "Basic Tables",
                    vec![
                        single_example(
                            "Simple Table",
                            Table::new(3)
                                .width(px(400.))
                                .header(vec!["Name", "Age", "City"])
                                .row(vec!["Alice", "28", "New York"])
                                .row(vec!["Bob", "32", "San Francisco"])
                                .row(vec!["Charlie", "25", "London"])
                                .into_any_element(),
                        ),
                        single_example(
                            "Two Column Table",
                            Table::new(2)
                                .header(vec!["Category", "Value"])
                                .width(px(300.))
                                .row(vec!["Revenue", "$100,000"])
                                .row(vec!["Expenses", "$75,000"])
                                .row(vec!["Profit", "$25,000"])
                                .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "Styled Tables",
                    vec![
                        single_example(
                            "Default",
                            Table::new(3)
                                .width(px(400.))
                                .header(vec!["Product", "Price", "Stock"])
                                .row(vec!["Laptop", "$999", "In Stock"])
                                .row(vec!["Phone", "$599", "Low Stock"])
                                .row(vec!["Tablet", "$399", "Out of Stock"])
                                .into_any_element(),
                        ),
                        single_example(
                            "Striped",
                            Table::new(3)
                                .width(px(400.))
                                .striped()
                                .header(vec!["Product", "Price", "Stock"])
                                .row(vec!["Laptop", "$999", "In Stock"])
                                .row(vec!["Phone", "$599", "Low Stock"])
                                .row(vec!["Tablet", "$399", "Out of Stock"])
                                .row(vec!["Headphones", "$199", "In Stock"])
                                .into_any_element(),
                        ),
                    ],
                ),
                example_group_with_title(
                    "Mixed Content Table",
                    vec![single_example(
                        "Table with Elements",
                        Table::new(5)
                            .width(px(840.))
                            .header(vec!["Status", "Name", "Priority", "Deadline", "Action"])
                            .row(vec![
                                Indicator::dot().color(Color::Success).into_any_element(),
                                "Project A".into_any_element(),
                                "High".into_any_element(),
                                "2023-12-31".into_any_element(),
                                Button::new("view_a", "View")
                                    .style(ButtonStyle::Filled)
                                    .full_width()
                                    .into_any_element(),
                            ])
                            .row(vec![
                                Indicator::dot().color(Color::Warning).into_any_element(),
                                "Project B".into_any_element(),
                                "Medium".into_any_element(),
                                "2024-03-15".into_any_element(),
                                Button::new("view_b", "View")
                                    .style(ButtonStyle::Filled)
                                    .full_width()
                                    .into_any_element(),
                            ])
                            .row(vec![
                                Indicator::dot().color(Color::Error).into_any_element(),
                                "Project C".into_any_element(),
                                "Low".into_any_element(),
                                "2024-06-30".into_any_element(),
                                Button::new("view_c", "View")
                                    .style(ButtonStyle::Filled)
                                    .full_width()
                                    .into_any_element(),
                            ])
                            .into_any_element(),
                    )],
                ),
            ])
            .into_any_element()
    }
}
