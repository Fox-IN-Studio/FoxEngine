#[cfg(test)]
mod tests {
    use crate::{World, EntityId, Component};

    #[test]
    fn test_entity_id_creation() {
        let id1 = EntityId(1);
        let id2 = EntityId(1);
        let id3 = EntityId(2);
        
        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_world_spawn_entity() {
        let world = World::new();
        
        let entity1 = world.spawn();
        let entity2 = world.spawn();
        
        assert_ne!(entity1.id, entity2.id);
        assert_eq!(entity1.id.0 + 1, entity2.id.0);
    }

    #[test]
    fn test_world_despawn_entity() {
        let world = World::new();
        
        let entity = world.spawn();
        let entity_id = entity.id;
        
        world.despawn(entity_id);
        
        // After despawn, entity should not exist anymore
        assert_eq!(world.entity_count(), 0);
    }

    #[test]
    fn test_multiple_entities() {
        let world = World::new();
        let mut entities = Vec::new();
        
        for _ in 0..100 {
            entities.push(world.spawn());
        }
        
        assert_eq!(entities.len(), 100);
        assert_eq!(world.entity_count(), 100);
        
        // All should have unique IDs
        for i in 0..entities.len() {
            for j in (i+1)..entities.len() {
                assert_ne!(entities[i].id, entities[j].id);
            }
        }
    }

    #[test]
    fn test_component_trait() {
        // Component is automatically implemented for types that are Send + Sync + 'static
        #[derive(Clone)]
        struct TestComponent {
            value: i32,
        }
        
        // No need to manually implement Component - it's a blanket implementation
        fn _assert_component<T: Component>() {}
        _assert_component::<TestComponent>();
        
        let comp = TestComponent { value: 42 };
        let _cloned = comp.clone();
    }

    #[test]
    fn test_world_concurrency() {
        use std::sync::Arc;
        use std::thread;
        
        let world = Arc::new(World::new());
        let mut handles = vec![];
        
        for _ in 0..4 {
            let world_clone = world.clone();
            let handle = thread::spawn(move || {
                for _ in 0..10 {
                    world_clone.spawn();
                }
            });
            handles.push(handle);
        }
        
        for handle in handles {
            handle.join().unwrap();
        }
        
        // Should have spawned 40 entities across 4 threads
        assert_eq!(world.entity_count(), 40);
    }
}
