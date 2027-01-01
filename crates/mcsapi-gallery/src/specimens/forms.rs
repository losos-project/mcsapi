use crate::{Category, Specimen};

pub(super) const SPECIMENS: &[Specimen] = &[
    Specimen {
        name: "Input",
        category: Category::Forms,
        source: "shadcn/ui",
        summary: "A single-line text field, plain or masked.",
        api: &["Input"],
    },
    Specimen {
        name: "Textarea",
        category: Category::Forms,
        source: "shadcn/ui",
        summary: "A multi-line text field.",
        api: &["Textarea"],
    },
    Specimen {
        name: "Label",
        category: Category::Forms,
        source: "shadcn/ui",
        summary: "The caption above a form control.",
        api: &["Label"],
    },
    Specimen {
        name: "Switch",
        category: Category::Forms,
        source: "shadcn/ui",
        summary: "Anything that is on or off. There is no tick box.",
        api: &["Switch"],
    },
    Specimen {
        name: "Radio Group",
        category: Category::Forms,
        source: "shadcn/ui",
        summary: "Exactly one choice from a short list.",
        api: &["RadioGroup"],
    },
    Specimen {
        name: "Slider",
        category: Category::Forms,
        source: "shadcn/ui",
        summary: "A value picked from a range, optionally stepped.",
        api: &["Slider"],
    },
    Specimen {
        name: "Select",
        category: Category::Forms,
        source: "shadcn/ui",
        summary: "One choice from a list that opens on click.",
        api: &["Select"],
    },
];
