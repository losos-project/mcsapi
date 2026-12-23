//! From the version of accesskit GPUI uses to the one used here.

use accesskit::{Action, Node, NodeId, Role, Toggled};
use mcsapi_canvas::Rect;
use smithay_gpui::gpui::accesskit as theirs;

/// An element as GPUI tells it, in the version of accesskit it uses.
pub(super) struct Told<'a>(pub(super) &'a theirs::Node);

impl Told<'_> {
    /// The same in the version used here, seen at `shown`. What is not seen
    /// is read out all the same, but cannot be pressed.
    pub(super) fn node(&self, shown: Option<Rect>) -> Node {
        let mut node = Node::new(Self::role(self.0.role()));
        macro_rules! copy {
            ($($get:ident $set:ident),*) => {$(
                if let Some(value) = self.0.$get() {
                    node.$set(value);
                }
            )*};
        }
        copy!(
            label set_label,
            value set_value,
            description set_description,
            placeholder set_placeholder,
            keyboard_shortcut set_keyboard_shortcut,
            numeric_value set_numeric_value,
            min_numeric_value set_min_numeric_value,
            max_numeric_value set_max_numeric_value,
            is_selected set_selected,
            is_expanded set_expanded,
            level set_level
        );
        if let Some(toggled) = self.0.toggled() {
            node.set_toggled(match toggled {
                theirs::Toggled::False => Toggled::False,
                theirs::Toggled::True => Toggled::True,
                theirs::Toggled::Mixed => Toggled::Mixed,
            });
        }
        let children = self.0.children().iter().map(|id| NodeId(id.0));
        node.set_children(children.collect::<Vec<_>>());
        let Some(shown) = shown else {
            return node;
        };
        node.set_bounds(accesskit::Rect {
            x0: shown.left().into(),
            y0: shown.top().into(),
            x1: shown.right().into(),
            y1: shown.bottom().into(),
        });
        // The two that input can do; see `Host::act`.
        if self.0.supports_action(theirs::Action::Click) {
            node.add_action(Action::Click);
        }
        if self.0.supports_action(theirs::Action::SetValue) {
            node.add_action(Action::SetValue);
        }
        node
    }

    /// The role of the same name, which has the same number.
    fn role(role: theirs::Role) -> Role {
        Role::n(role as u8).unwrap_or(Role::Unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_versions_number_the_roles_alike() {
        for number in 0..=u8::MAX {
            let theirs = theirs::Role::n(number).map(|role| format!("{role:?}"));
            let ours = Role::n(number).map(|role| format!("{role:?}"));
            assert_eq!(theirs, ours, "role {number}");
        }
    }
}
