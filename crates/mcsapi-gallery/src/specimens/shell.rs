use crate::{Category, Specimen};

pub(super) const SPECIMENS: &[Specimen] = &[Specimen {
    name: "Workspace Bar",
    category: Category::Shell,
    source: "mcsapi",
    summary: "The shell's workspace switcher.",
    api: &["gpui_workspace_bar"],
}];
