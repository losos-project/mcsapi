//! Dialogs inside the window.

use gpui::{Context, Div, ParentElement, Styled, Window, div};
use mcsapi_components_gpui::{
    AlertDialog, AlertDialogAction, Button, ButtonVariant, Dialog, Input, Label, Tokens, toast,
    typography,
};

use super::{GalleryView, any, row, rows};

pub(super) fn dialog(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    let name = view.profile_name.clone();
    let entity = cx.entity();
    rows([row(
        t,
        "Edit profile",
        [
            any(Button::new("Open dialog")
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.profile_open = true;
                    cx.notify();
                }))),
            any(Dialog::new(view.profile_open, "Edit profile")
                .description("Make changes to your profile here. Click save when you're done.")
                .on_close(move |_, cx| {
                    entity.update(cx, |this, cx| {
                        this.profile_open = false;
                        cx.notify();
                    });
                })
                .child(Label::new("Name"))
                .child(Input::new(&view.profile_name))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .child(Button::new("Save changes").on_click(cx.listener(
                            move |this, _, _, cx| {
                                this.profile_open = false;
                                let saved = name.read(cx).text().to_owned();
                                toast(cx, "Profile saved", Some(saved.into()));
                                cx.notify();
                            },
                        ))),
                )),
        ],
    )])
}

pub(super) fn alert_dialog(
    view: &mut GalleryView,
    t: &Tokens,
    _: &mut Window,
    cx: &mut Context<GalleryView>,
) -> Div {
    let answered = |dialog: &'static str| {
        cx.listener(
            move |this: &mut GalleryView, action: &AlertDialogAction, _, cx| {
                this.delete_open = false;
                this.publish_open = false;
                let verb = match action {
                    AlertDialogAction::Confirm => "confirmed",
                    _ => "cancelled",
                };
                this.answer = Some(format!("{dialog}: {verb}"));
                cx.notify();
            },
        )
    };
    let mut rows_list = vec![row(
        t,
        "Variants",
        [
            any(Button::new("Delete account")
                .variant(ButtonVariant::Destructive)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.delete_open = true;
                    cx.notify();
                }))),
            any(Button::new("Publish")
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.publish_open = true;
                    cx.notify();
                }))),
            any(AlertDialog::new(view.delete_open, "Are you absolutely sure?")
                .description(
                    "This permanently deletes your account and removes your data from our servers.",
                )
                .confirm_text("Delete")
                .destructive(true)
                .on_action(answered("Delete"))),
            any(AlertDialog::new(view.publish_open, "Publish this post?")
                .description("Everyone with the link will be able to read it.")
                .confirm_text("Publish")
                .cancel_text("Not yet")
                .on_action(answered("Publish"))),
        ],
    )];
    if let Some(answer) = &view.answer {
        rows_list.push(row(
            t,
            "Last answer",
            [any(typography::muted(t, answer.clone()))],
        ));
    }
    rows(rows_list)
}
