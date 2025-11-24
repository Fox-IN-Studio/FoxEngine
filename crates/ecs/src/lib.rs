pub mod entity;
pub mod component;
pub mod world;
#[cfg(test)]
mod tests;

pub use entity::{Entity, EntityId};
pub use component::Component;
pub use world::World;

/// ECS error types
#[derive(Debug, thiserror::Error)]
pub enum EcsError {
    #[error("Entity not found: {0}")]
    EntityNotFound(EntityId),
    
    #[error("Component not found")]
    ComponentNotFound,
}
