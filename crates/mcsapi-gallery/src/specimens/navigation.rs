use crate::{Category, Specimen};

pub(super) const SPECIMENS: &[Specimen] = &[
    Specimen {
        name: "Tabs",
        category: Category::Navigation,
        source: "shadcn/ui",
        summary: "Switches between views that share one place.",
        api: &["Tabs"],
    },
    Specimen {
        name: "Breadcrumb",
        category: Category::Navigation,
        source: "shadcn/ui",
        summary: "The path to the current page, with links back up.",
        api: &["breadcrumb"],
    },
    Specimen {
        name: "Pagination",
        category: Category::Navigation,
        source: "shadcn/ui",
        summary: "Moves through numbered pages, eliding long runs.",
        api: &["Pagination", "page_window"],
    },
    Specimen {
        name: "Menu Bar",
        category: Category::Navigation,
        source: "mcsapi",
        summary: "The app's menus, in the desktop's top bar where it has a place for them.",
        api: &["MenuBar", "Menu", "MenuItem"],
    },
    Specimen {
        name: "Collapsible",
        category: Category::Navigation,
        source: "shadcn/ui",
        summary: "A header that shows or hides the content under it.",
        api: &["Collapsible"],
    },
    Specimen {
        name: "Accordion",
        category: Category::Navigation,
        source: "shadcn/ui",
        summary: "A stack of collapsibles separated by rules.",
        api: &["accordion_item"],
    },
    Specimen {
        name: "Table",
        category: Category::Navigation,
        source: "shadcn/ui",
        summary: "Rows of text under column headers, highlighted on hover.",
        api: &["Table"],
    },
    Specimen {
        name: "Scroll Area",
        category: Category::Navigation,
        source: "shadcn/ui",
        summary: "What does not fit scrolls, down or sideways, with a bar to drag.",
        api: &["ScrollArea", "ScrollBar"],
    },
];
