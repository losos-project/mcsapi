use crate::{Category, Specimen};

pub(super) const SPECIMENS: &[Specimen] = &[
    Specimen {
        name: "Dialog",
        category: Category::Overlays,
        source: "shadcn/ui",
        summary: "A modal window over a dimmed backdrop; Escape closes it.",
        api: &["Dialog"],
    },
    Specimen {
        name: "Alert Dialog",
        category: Category::Overlays,
        source: "shadcn/ui",
        summary: "A modal question that needs an answer before going on.",
        api: &["AlertDialog", "AlertDialogAction"],
    },
    Specimen {
        name: "Native Dialog",
        category: Category::Overlays,
        source: "mcsapi",
        summary: "A dialog in a window of its own, over the dimmed app.",
        api: &["NativeDialog"],
    },
    Specimen {
        name: "Error Dialog",
        category: Category::Overlays,
        source: "mcsapi",
        summary: "An error the app reports, as an alert dialog that links into the documentation.",
        api: &["ErrorDialog", "ErrorDialogResponse"],
    },
    Specimen {
        name: "Tooltip",
        category: Category::Overlays,
        source: "shadcn/ui",
        summary: "A short hint shown while the pointer rests on a widget.",
        api: &["tooltip"],
    },
    Specimen {
        name: "Toast",
        category: Category::Overlays,
        source: "shadcn/ui (Sonner)",
        summary: "A brief notice in the corner that dismisses itself.",
        api: &["toast", "toasts", "Toast", "Toaster"],
    },
    Specimen {
        name: "On-Screen Display",
        category: Category::Overlays,
        source: "mcsapi",
        summary: "What a key just did, such as the volume, over everything for a moment.",
        api: &["Osd", "OsdHost"],
    },
];
