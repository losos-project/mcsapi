//! Registering components and listing the registered ones.

use std::sync::LazyLock;

use collections::HashMap;
use gpui::SharedString;
use parking_lot::RwLock;

use crate::{Component, ComponentId, ComponentMetadata};

pub fn components() -> ComponentRegistry {
    COMPONENT_DATA.read().clone()
}

pub fn init() {
    for f in inventory::iter::<ComponentFn>() {
        (f.0)();
    }
}

pub struct ComponentFn(fn());

impl ComponentFn {
    pub const fn new(f: fn()) -> Self {
        Self(f)
    }
}

inventory::collect!(ComponentFn);

pub fn register_component<T: Component>() {
    let id = T::id();
    let metadata = ComponentMetadata {
        id: id.clone(),
        description: SharedString::new_static(T::description()),
        name: SharedString::new_static(T::name()),
        preview: T::preview,
        scope: T::scope(),
        sort_name: SharedString::new_static(T::sort_name()),
        status: T::status(),
    };

    let mut data = COMPONENT_DATA.write();
    data.components.insert(id, metadata);
}

pub static COMPONENT_DATA: LazyLock<RwLock<ComponentRegistry>> =
    LazyLock::new(|| RwLock::new(ComponentRegistry::default()));

#[derive(Default, Clone)]
pub struct ComponentRegistry {
    components: HashMap<ComponentId, ComponentMetadata>,
}

impl ComponentRegistry {
    pub fn previews(&self) -> impl Iterator<Item = &ComponentMetadata> {
        self.components.values()
    }

    #[must_use]
    pub fn sorted_previews(&self) -> Vec<ComponentMetadata> {
        let mut previews: Vec<_> = self.previews().cloned().collect();
        previews.sort_by_key(ComponentMetadata::name);
        previews
    }

    #[must_use]
    pub fn components(&self) -> Vec<&ComponentMetadata> {
        self.components.values().collect()
    }

    #[must_use]
    pub fn sorted_components(&self) -> Vec<ComponentMetadata> {
        let mut components: Vec<ComponentMetadata> =
            self.components().into_iter().cloned().collect();
        components.sort_by_key(ComponentMetadata::name);
        components
    }

    #[must_use]
    pub fn component_map(&self) -> HashMap<ComponentId, ComponentMetadata> {
        self.components.clone()
    }

    #[must_use]
    pub fn get(&self, id: &ComponentId) -> Option<&ComponentMetadata> {
        self.components.get(id)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.components.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }
}
