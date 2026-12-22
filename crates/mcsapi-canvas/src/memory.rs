//! What is kept from frame to frame for something on the canvas.

use std::{
    any::{Any, TypeId},
    collections::HashMap,
    fmt,
};

use crate::Id;

/// One value of each type for each name.
#[derive(Default)]
pub(crate) struct Memory(HashMap<(Id, TypeId), Box<dyn Any + Send>>);

impl Memory {
    pub(crate) fn get<T: Any + Clone>(&self, id: Id) -> Option<T> {
        let value = self.0.get(&(id, TypeId::of::<T>()))?;
        value.downcast_ref().cloned()
    }

    pub(crate) fn set<T: Any + Send>(&mut self, id: Id, value: T) {
        self.0.insert((id, TypeId::of::<T>()), Box::new(value));
    }
}

impl fmt::Debug for Memory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Memory").field(&self.0.len()).finish()
    }
}
