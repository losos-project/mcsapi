//! Pointing a copied node's references at the merged tree's IDs.

use std::collections::{HashMap, HashSet};

use accesskit::{Node, NodeId};

use super::merger::{Merger, Source};

impl Merger {
    /// Renumbers every reference a node holds to other nodes, dropping the
    /// ones that point outside its tree. A dangling text selection makes
    /// the AT-SPI adapter panic, so none may survive.
    pub(super) fn relink(
        &mut self,
        node: &mut Node,
        by_id: &HashMap<NodeId, &Node>,
        source: &dyn Fn(NodeId) -> Source,
        seen: &mut HashSet<Source>,
    ) {
        let mut map = |id: NodeId| by_id.contains_key(&id).then(|| self.id(source(id), seen));
        macro_rules! many {
            ($($get:ident $set:ident),*) => {$(
                let ids: Vec<NodeId> = node.$get().iter().filter_map(|id| map(*id)).collect();
                node.$set(ids);
            )*};
        }
        many!(
            labelled_by set_labelled_by,
            described_by set_described_by,
            controls set_controls,
            details set_details,
            flow_to set_flow_to,
            owns set_owns,
            radio_group set_radio_group
        );
        macro_rules! one {
            ($($get:ident $set:ident $clear:ident),*) => {$(
                match node.$get().and_then(&mut map) {
                    Some(id) => node.$set(id),
                    None => node.$clear(),
                }
            )*};
        }
        one!(
            active_descendant set_active_descendant clear_active_descendant,
            error_message set_error_message clear_error_message,
            in_page_link_target set_in_page_link_target clear_in_page_link_target,
            member_of set_member_of clear_member_of,
            next_on_line set_next_on_line clear_next_on_line,
            previous_on_line set_previous_on_line clear_previous_on_line,
            popup_for set_popup_for clear_popup_for
        );
        if let Some(selection) = node.text_selection().copied() {
            match (map(selection.anchor.node), map(selection.focus.node)) {
                (Some(anchor), Some(focus)) => node.set_text_selection(accesskit::TextSelection {
                    anchor: accesskit::TextPosition {
                        node: anchor,
                        ..selection.anchor
                    },
                    focus: accesskit::TextPosition {
                        node: focus,
                        ..selection.focus
                    },
                }),
                _ => node.clear_text_selection(),
            }
        }
    }
}
