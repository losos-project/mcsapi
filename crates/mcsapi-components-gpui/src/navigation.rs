//! Tabs, breadcrumbs, disclosure, and tables.

mod breadcrumb;
mod collapsible;
mod fold;
mod table;
mod tabs;

pub use self::{
    breadcrumb::breadcrumb,
    collapsible::{Collapsible, accordion_item},
    table::Table,
    tabs::Tabs,
};
