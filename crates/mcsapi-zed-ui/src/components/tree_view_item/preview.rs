//! The component preview of [`TreeViewItem`].

use gpui::AnyElement;

use super::TreeViewItem;
use crate::prelude::*;

impl Component for TreeViewItem {
    fn scope() -> ComponentScope {
        ComponentScope::Navigation
    }

    fn description() -> &'static str {
        "A hierarchical list of items that may have a parent-child relationship \
        where children can be toggled into view by expanding or collapsing their parent item."
    }

    fn preview(_window: &mut Window, cx: &mut App) -> AnyElement {
        let container = || {
            v_flex()
                .p_2()
                .w_64()
                .border_1()
                .border_color(cx.theme().colors().border_variant)
                .bg(cx.theme().colors().panel_background)
        };

        example_group(vec![
            single_example(
                "Basic Tree View",
                container()
                    .child(
                        TreeViewItem::new("index-1", "Tree Item Root #1")
                            .root_item(true)
                            .toggle_state(true),
                    )
                    .child(TreeViewItem::new("index-2", "Tree Item #2"))
                    .child(TreeViewItem::new("index-3", "Tree Item #3"))
                    .child(TreeViewItem::new("index-4", "Tree Item Root #2").root_item(true))
                    .child(TreeViewItem::new("index-5", "Tree Item #5"))
                    .child(TreeViewItem::new("index-6", "Tree Item #6"))
                    .into_any_element(),
            ),
            single_example(
                "Active Child",
                container()
                    .child(TreeViewItem::new("index-1", "Tree Item Root #1").root_item(true))
                    .child(TreeViewItem::new("index-2", "Tree Item #2").toggle_state(true))
                    .child(TreeViewItem::new("index-3", "Tree Item #3"))
                    .into_any_element(),
            ),
            single_example(
                "Focused Parent",
                container()
                    .child(
                        TreeViewItem::new("index-1", "Tree Item Root #1")
                            .root_item(true)
                            .focused(true)
                            .toggle_state(true),
                    )
                    .child(TreeViewItem::new("index-2", "Tree Item #2"))
                    .child(TreeViewItem::new("index-3", "Tree Item #3"))
                    .into_any_element(),
            ),
            single_example(
                "Focused Child",
                container()
                    .child(
                        TreeViewItem::new("index-1", "Tree Item Root #1")
                            .root_item(true)
                            .toggle_state(true),
                    )
                    .child(TreeViewItem::new("index-2", "Tree Item #2").focused(true))
                    .child(TreeViewItem::new("index-3", "Tree Item #3"))
                    .into_any_element(),
            ),
        ])
        .into_any_element()
    }
}
