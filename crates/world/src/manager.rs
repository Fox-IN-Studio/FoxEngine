use foxengine_ecs::World;
use parking_lot::RwLock;
use std::sync::Arc;

pub struct WorldManager {
    ecs_world: Arc<RwLock<World>>,
}

impl WorldManager {
    pub fn new() -> Self {
        Self {
            ecs_world: Arc::new(RwLock::new(World::new())),
        }
    }

    pub fn get_world(&self) -> Arc<RwLock<World>> {
        self.ecs_world.clone()
    }
}
