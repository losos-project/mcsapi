use crate::{Category, Specimen};

pub(super) const SPECIMENS: &[Specimen] = &[
    Specimen {
        name: "Button",
        category: Category::Actions,
        source: "shadcn/ui",
        summary: "Triggers an action. Six variants and four sizes.",
        api: &["Button", "ButtonVariant", "ButtonSize"],
    },
    Specimen {
        name: "Badge",
        category: Category::Actions,
        source: "shadcn/ui",
        summary: "A small status or count label.",
        api: &["Badge", "BadgeVariant"],
    },
    Specimen {
        name: "Toggle",
        category: Category::Actions,
        source: "shadcn/ui",
        summary: "A two-state button that stays pressed.",
        api: &["Toggle"],
    },
    Specimen {
        name: "Toggle Group",
        category: Category::Actions,
        source: "shadcn/ui",
        summary: "A row of toggles where at most one is pressed.",
        api: &["ToggleGroup"],
    },
    Specimen {
        name: "Kbd",
        category: Category::Actions,
        source: "shadcn/ui",
        summary: "A keyboard key or shortcut.",
        api: &["Kbd"],
    },
];
