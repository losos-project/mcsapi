//! What the registry knows of one component.

use gpui::{AnyElement, App, SharedString, Window};

use crate::{ComponentScope, ComponentStatus};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ComponentId(pub &'static str);

#[derive(Clone)]
pub struct ComponentMetadata {
    pub(crate) id: ComponentId,
    pub(crate) description: SharedString,
    pub(crate) name: SharedString,
    pub(crate) preview: fn(&mut Window, &mut App) -> AnyElement,
    pub(crate) scope: ComponentScope,
    pub(crate) sort_name: SharedString,
    pub(crate) status: ComponentStatus,
}

impl ComponentMetadata {
    #[must_use]
    pub fn id(&self) -> ComponentId {
        self.id.clone()
    }

    #[must_use]
    pub fn description(&self) -> SharedString {
        self.description.clone()
    }

    #[must_use]
    pub fn name(&self) -> SharedString {
        self.name.clone()
    }

    #[must_use]
    pub fn preview(&self) -> fn(&mut Window, &mut App) -> AnyElement {
        self.preview
    }

    #[must_use]
    pub fn scope(&self) -> ComponentScope {
        self.scope.clone()
    }

    #[must_use]
    pub fn sort_name(&self) -> SharedString {
        self.sort_name.clone()
    }

    #[must_use]
    pub fn scopeless_name(&self) -> SharedString {
        self.name
            .clone()
            .split("::")
            .last()
            .unwrap_or(&self.name)
            .to_string()
            .into()
    }

    #[must_use]
    pub fn status(&self) -> ComponentStatus {
        self.status.clone()
    }
}
