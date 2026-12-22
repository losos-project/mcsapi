//! The specimens, one module per group of related widgets.

mod actions;
mod display;
mod forms;
mod navigation;
mod overlays;
mod shell;

use crate::Specimen;

/// Every module's specimens.
pub(crate) const ALL: [&[Specimen]; 6] = [
    actions::SPECIMENS,
    forms::SPECIMENS,
    display::SPECIMENS,
    navigation::SPECIMENS,
    overlays::SPECIMENS,
    shell::SPECIMENS,
];
