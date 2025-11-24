use crate::{Entity, EntityId};
use std::collections::HashMap;
use parking_lot::RwLock;

/// ECS World - minimal implementation
pub struct World {
    entities: RwLock<HashMap<EntityId, Entity>>,
}

impl World {
    pub fn new() -> Self {
        Self {
            entities: RwLock::new(HashMap::new()),
        }
    }

    pub fn spawn(&self) -> Entity {
        let entity = Entity::new();
        self.entities.write().insert(entity.id, entity);
        entity
    }

    pub fn despawn(&self, entity_id: EntityId) {
        self.entities.write().remove(&entity_id);
    }

    pub fn entity_count(&self) -> usize {
        self.entities.read().len()
    }
}
