use std::net::SocketAddr;
use foxengine_ecs::EntityId;

/// Player data
pub struct Player {
    pub entity_id: EntityId,
    pub runtime_id: u64,
    pub username: String,
    pub uuid: String,
    pub xuid: String,
    pub addr: SocketAddr,
    pub spawned: bool,
    pub network_settings_sent: bool,
}

impl Player {
    pub fn new(
        entity_id: EntityId,
        runtime_id: u64,
        username: String,
        uuid: String,
        xuid: String,
        addr: SocketAddr,
    ) -> Self {
        Self {
            entity_id,
            runtime_id,
            username,
            uuid,
            xuid,
            addr,
            spawned: false,
            network_settings_sent: false,
        }
    }
}
