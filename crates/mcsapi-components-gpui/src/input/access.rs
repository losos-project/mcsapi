//! What a screen reader is told of a [`TextInput`], and lets the person do.

use gpui::{
    AccessibleAction, Context, Div, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    accesskit::ActionData,
};

use super::TextInput;

impl TextInput {
    /// Sets the text shown while the field is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets what the field is called, which only a screen reader says. The
    /// placeholder says enough where there is one.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Changes what the field is called.
    pub fn set_label(&mut self, label: impl Into<SharedString>, cx: &mut Context<Self>) {
        let label = label.into();
        if self.label != label {
            self.label = label;
            cx.notify();
        }
    }

    /// Names `element` as this field. What is in a masked one stays unsaid.
    pub(super) fn describe(&self, element: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let role = match (self.mode.masked, self.mode.multiline) {
            (true, _) => Role::PasswordInput,
            (false, true) => Role::MultilineTextInput,
            (false, false) => Role::TextInput,
        };
        let mut element = element
            .role(role)
            .aria_placeholder(self.placeholder.clone());
        if !self.label.is_empty() {
            element = element.aria_label(self.label.clone());
        }
        if !self.mode.masked {
            element = element.aria_value(self.content.clone());
        }
        if self.mode.disabled {
            return element;
        }
        let this = cx.entity().downgrade();
        element.on_a11y_action(AccessibleAction::SetValue, move |data, _, cx| {
            if let Some(ActionData::Value(text)) = data {
                // Without the field there is nobody to tell.
                let _ = this.update(cx, |this, cx| this.set_text(text.to_string(), cx));
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Element as _, InteractiveElement as _, Role, TestAppContext,
        accesskit::Node, div,
    };

    use super::TextInput;

    /// What a screen reader is told of a field that holds "hunter2".
    fn told(cx: &mut TestAppContext, make: impl FnOnce(TextInput) -> TextInput) -> (Role, Node) {
        let field = cx.new(|cx| make(TextInput::new(cx).label("Secret").with_text("hunter2")));
        field.update(cx, |field, cx| {
            let element = field.describe(div().id("field"), cx);
            let role = element.a11y_role().expect("a field has a role");
            let mut node = Node::new(role);
            element.write_a11y_info(&mut node);
            (role, node)
        })
    }

    #[gpui::test]
    fn a_field_says_what_it_is_and_what_is_in_it(cx: &mut TestAppContext) {
        let (role, node) = told(cx, |field| field);
        assert_eq!(role, Role::TextInput);
        assert_eq!(
            (node.label(), node.value()),
            (Some("Secret"), Some("hunter2"))
        );
    }

    #[gpui::test]
    fn a_password_stays_unsaid(cx: &mut TestAppContext) {
        let (role, node) = told(cx, |field| field.masked(true));
        assert_eq!(role, Role::PasswordInput);
        assert_eq!((node.label(), node.value()), (Some("Secret"), None));
        assert!(!format!("{node:?}").contains("hunter2"));
    }
}
