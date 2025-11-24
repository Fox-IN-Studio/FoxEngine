use foxengine_network::{NetworkServer, NetworkEvent};
use foxengine_protocol::*;
use foxengine_world::WorldManager;
use foxengine_runtime::Scheduler;
use crate::player::Player;

use bytes::{Bytes, BytesMut};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::Arc;
use parking_lot::RwLock;

pub struct GameServer {
    world_manager: Arc<WorldManager>,
    scheduler: Arc<Scheduler>,
    players: Arc<RwLock<HashMap<SocketAddr, Player>>>,
    login_handler: Arc<LoginHandler>,
    next_runtime_id: Arc<std::sync::atomic::AtomicU64>,
    network_settings_sent: Arc<RwLock<HashSet<SocketAddr>>>,
}

impl GameServer {
    pub fn new() -> Self {
        let num_threads = num_cpus::get().max(4);
        tracing::info!("Initializing game server with {} worker threads", num_threads);

        Self {
            world_manager: Arc::new(WorldManager::new()),
            scheduler: Arc::new(Scheduler::new(num_threads)),
            players: Arc::new(RwLock::new(HashMap::new())),
            login_handler: Arc::new(LoginHandler::new()),
            next_runtime_id: Arc::new(std::sync::atomic::AtomicU64::new(1)),
            network_settings_sent: Arc::new(RwLock::new(HashSet::new())),
        }
    }

    pub async fn run(self, bind_addr: impl Into<SocketAddr>) -> anyhow::Result<()> {
        let network_server = NetworkServer::bind(bind_addr).await?;
        let mut handle = network_server.run().await?;

        tracing::info!("FoxEngine server is running!");
        tracing::info!("Minecraft Bedrock clients can now connect");

        loop {
            match handle.recv_event().await {
                Some(NetworkEvent::Connected { addr, client_guid }) => {
                    tracing::info!("Client connected: {} (GUID: {})", addr, client_guid);
                    
                    // Protocol 860: Client expects NetworkSettings immediately after RakNet connection
                    // Give client a tiny delay to stabilize connection
                    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
                    
                    if !self.network_settings_sent.read().contains(&addr) {
                        tracing::info!("📤 Sending NetworkSettings to {}", addr);
                        if let Err(e) = self.send_network_settings(&handle, addr).await {
                            tracing::error!("❌ Failed to send NetworkSettings to {}: {}", addr, e);
                        } else {
                            self.network_settings_sent.write().insert(addr);
                            tracing::info!("✅ NetworkSettings sent, waiting for Login packet from client...");
                        }
                    }
                }
                Some(NetworkEvent::Disconnected { addr }) => {
                    tracing::info!("Client disconnected: {}", addr);
                    self.players.write().remove(&addr);
                    self.network_settings_sent.write().remove(&addr);
                }
                Some(NetworkEvent::Packet { addr, data }) => {
                    tracing::info!("📨 Received packet from {}: {} bytes, first byte: 0x{:02x}", 
                        addr, data.len(), if data.is_empty() { 0 } else { data[0] });
                    
                    if let Err(e) = self.handle_game_packet(&handle, addr, data).await {
                        tracing::warn!("Failed to handle packet from {}: {}", addr, e);
                    }
                }
                None => {
                    tracing::warn!("Network event channel closed");
                    break;
                }
            }
        }

        Ok(())
    }

    async fn handle_game_packet(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
        data: Bytes,
    ) -> anyhow::Result<()> {
        // Log all incoming game packets
        if !data.is_empty() {
            tracing::debug!("📦 Game packet received: ID=0x{:02x}, size={} bytes from {}", data[0], data.len(), addr);
        }
        
        // Check if this is a batch packet
        if !data.is_empty() && data[0] == 0xfe {
            match serialization::BatchPacket::decode(data) {
                Ok(packets) => {
                    tracing::debug!("Decoded batch packet with {} sub-packets from {}", packets.len(), addr);
                    for packet_data in packets {
                        self.handle_single_packet(handle, addr, packet_data).await?;
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to decode batch packet from {}: {} - skipping", addr, e);
                    // Don't fail - just skip this batch packet
                    // The client might send non-batch 0xfe packets in some cases
                }
            }
        } else {
            self.handle_single_packet(handle, addr, data).await?;
        }

        Ok(())
    }

    async fn handle_single_packet(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
        data: Bytes,
    ) -> anyhow::Result<()> {
        if data.is_empty() {
            return Ok(());
        }

        let packet_id = PacketId::from_u8(data[0]);
        
        tracing::trace!("Received packet ID: {:02x} from {}, size: {} bytes", data[0], addr, data.len());
        
        match packet_id {
            Some(PacketId::RequestNetworkSettings) => {
                tracing::info!("📨 RequestNetworkSettings from {} - sending NetworkSettings", addr);
                self.send_network_settings(handle, addr).await?;
                self.network_settings_sent.write().insert(addr);
            }
            Some(PacketId::Login) => {
                tracing::debug!("Login packet from {}, size: {} bytes", addr, data.len());
                
                // Try to handle login - if it fails due to empty data, it means client 
                // sent Login before receiving NetworkSettings (race condition).
                // Client will resend Login after receiving NetworkSettings.
                match self.handle_login(handle, addr, data).await {
                    Ok(_) => {},
                    Err(e) if e.to_string().contains("Login data is empty") => {
                        tracing::debug!("Ignoring empty Login from {} - client will retry after NetworkSettings", addr);
                    }
                    Err(e) => return Err(e),
                }
            }
            Some(PacketId::ClientToServerHandshake) => {
                tracing::debug!("ClientToServerHandshake from {}", addr);
                // Encryption disabled, just send play status
                self.send_play_status(handle, addr, PlayStatus::LoginSuccess).await?;
            }
            Some(PacketId::ResourcePackClientResponse) => {
                tracing::debug!("ResourcePackClientResponse from {}", addr);
                self.handle_resource_pack_response(handle, addr, data).await?;
            }
            Some(PacketId::RequestChunkRadius) => {
                tracing::debug!("RequestChunkRadius from {}", addr);
                self.handle_chunk_radius_request(handle, addr).await?;
            }
            Some(PacketId::SetLocalPlayerAsInitialized) => {
                tracing::info!("✅ Player fully initialized and ready: {}", addr);
                // Client has finished loading and is ready to play
            }
            _ => {
                tracing::trace!("Unhandled packet ID: {:02x} from {}", data[0], addr);
            }
        }

        Ok(())
    }

    async fn send_network_settings(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
    ) -> anyhow::Result<()> {
        let packet = NetworkSettingsPacket::new(COMPRESSION_THRESHOLD as u16);
        let data = packet.encode();
        
        tracing::info!("NetworkSettings packet data (raw): {:02x?}", data);
        
        // NetworkSettings MUST be sent uncompressed (no batch)
        let game_packet = GamePacket::new(PacketId::NetworkSettings, data);
        let encoded = game_packet.encode();
        
        tracing::info!("🔍 Full NetworkSettings packet hex: {:02x?}", encoded);
        tracing::info!("Sending NetworkSettings (packet ID: 0x{:02x}, size: {} bytes) to {}", 
            encoded[0], encoded.len(), addr);
        
        handle.send_packet(addr, encoded).await?;
        
        tracing::info!("✅ NetworkSettings sent! Threshold={}, Algorithm=ZLIB to {}", COMPRESSION_THRESHOLD, addr);

        Ok(())
    }

    async fn handle_login(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
        data: Bytes,
    ) -> anyhow::Result<()> {
        let login_result = self.login_handler.handle_login(data)?;
        
        tracing::info!("Player {} logged in from {}", login_result.username, addr);

        // Create player entity
        let world = self.world_manager.get_world();
        let entity = world.write().spawn();
        let runtime_id = self.next_runtime_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        let player = Player::new(
            entity.id,
            runtime_id,
            login_result.username,
            login_result.uuid,
            login_result.xuid,
            addr,
        );

        self.players.write().insert(addr, player);

        // Send play status
        self.send_play_status(handle, addr, PlayStatus::LoginSuccess).await?;

        // Send resource packs info
        self.send_resource_packs_info(handle, addr).await?;

        Ok(())
    }

    async fn send_play_status(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
        status: PlayStatus,
    ) -> anyhow::Result<()> {
        let packet = PlayStatusPacket::new(status);
        let data = packet.encode();
        
        let game_packet = GamePacket::new(PacketId::PlayStatus, data);
        let batch = serialization::BatchPacket::encode(&[game_packet.encode()])?;
        
        handle.send_packet(addr, batch).await?;

        Ok(())
    }

    async fn send_resource_packs_info(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
    ) -> anyhow::Result<()> {
        let packet = ResourcePacksInfoPacket::new();
        let data = packet.encode();
        
        let game_packet = GamePacket::new(PacketId::ResourcePacksInfo, data);
        let batch = serialization::BatchPacket::encode(&[game_packet.encode()])?;
        
        handle.send_packet(addr, batch).await?;

        Ok(())
    }

    async fn handle_resource_pack_response(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
        mut data: Bytes,
    ) -> anyhow::Result<()> {
        use bytes::Buf;
        
        // Skip packet ID
        data.advance(1);
        
        // Read status
        let status = if !data.is_empty() {
            data.get_u8()
        } else {
            0
        };

        tracing::debug!("Resource pack response status: {}", status);

        match status {
            3 => { // HaveAllPacks
                // Send resource pack stack
                let packet = ResourcePackStackPacket::new();
                let pack_data = packet.encode();
                let game_packet = GamePacket::new(PacketId::ResourcePackStack, pack_data);
                let batch = serialization::BatchPacket::encode(&[game_packet.encode()])?;
                handle.send_packet(addr, batch).await?;
            }
            4 => { // Completed
                // Start game
                self.start_game(handle, addr).await?;
            }
            _ => {}
        }

        Ok(())
    }

    async fn start_game(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
    ) -> anyhow::Result<()> {
        let (entity_id, runtime_id, username) = {
            let players = self.players.read();
            let player = players.get(&addr).ok_or_else(|| anyhow::anyhow!("Player not found"))?;
            (player.entity_id.0 as i64, player.runtime_id, player.username.clone())
        };

        let mut packets = Vec::new();

        // Start game packet
        let start_game = StartGamePacket::new(entity_id, runtime_id);
        let game_packet = GamePacket::new(PacketId::StartGame, start_game.encode());
        packets.push(game_packet.encode());

        // Biome definitions
        let biome_defs = BiomeDefinitionListPacket;
        let game_packet = GamePacket::new(PacketId::BiomeDefinitionList, biome_defs.encode());
        packets.push(game_packet.encode());

        let batch = serialization::BatchPacket::encode(&packets)?;
        handle.send_packet(addr, batch).await?;

        // Send creative content (required for creative mode items)
        self.send_creative_content(handle, addr).await?;

        // Send available commands
        self.send_available_commands(handle, addr).await?;

        // Mark player as spawned
        if let Some(player) = self.players.write().get_mut(&addr) {
            player.spawned = true;
        }

        // Send play status spawn
        self.send_play_status(handle, addr, PlayStatus::PlayerSpawn).await?;

        // Send time
        self.send_set_time(handle, addr, 6000).await?;

        // Send chunk publisher update (tells client where to expect chunks from)
        self.send_chunk_publisher_update(handle, addr, 0, 64, 0, 4).await?;

        // Send some initial chunks around spawn
        self.send_initial_chunks(handle, addr).await?;

        tracing::info!("Player {} spawned successfully", username);

        Ok(())
    }

    async fn handle_chunk_radius_request(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
    ) -> anyhow::Result<()> {
        // Send chunk radius updated
        let mut data = BytesMut::new();
        packets::write_varint32(&mut data, 4); // Radius
        
        let game_packet = GamePacket::new(PacketId::ChunkRadiusUpdated, data.freeze());
        let batch = serialization::BatchPacket::encode(&[game_packet.encode()])?;
        
        handle.send_packet(addr, batch).await?;

        tracing::debug!("Chunk radius updated for {}", addr);

        Ok(())
    }

    async fn send_creative_content(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
    ) -> anyhow::Result<()> {
        let packet = CreativeContentPacket::new();
        let game_packet = GamePacket::new(PacketId::CreativeContent, packet.encode());
        let batch = serialization::BatchPacket::encode(&[game_packet.encode()])?;
        
        handle.send_packet(addr, batch).await?;
        tracing::debug!("Sent CreativeContent to {}", addr);

        Ok(())
    }

    async fn send_available_commands(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
    ) -> anyhow::Result<()> {
        let packet = AvailableCommandsPacket::new();
        let game_packet = GamePacket::new(PacketId::AvailableCommands, packet.encode());
        let batch = serialization::BatchPacket::encode(&[game_packet.encode()])?;
        
        handle.send_packet(addr, batch).await?;
        tracing::debug!("Sent AvailableCommands to {}", addr);

        Ok(())
    }

    async fn send_chunk_publisher_update(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
        x: i32,
        y: i32,
        z: i32,
        radius: u32,
    ) -> anyhow::Result<()> {
        let packet = NetworkChunkPublisherUpdatePacket::new(x, y, z, radius);
        let game_packet = GamePacket::new(PacketId::NetworkChunkPublisherUpdate, packet.encode());
        let batch = serialization::BatchPacket::encode(&[game_packet.encode()])?;
        
        handle.send_packet(addr, batch).await?;
        tracing::debug!("Sent NetworkChunkPublisherUpdate to {} (pos: {},{},{}, radius: {})", addr, x, y, z, radius);

        Ok(())
    }

    async fn send_initial_chunks(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
    ) -> anyhow::Result<()> {
        // Send chunks around spawn (0, 0)
        let radius = 1; // 3x3 chunks - start small
        let mut chunk_count = 0;
        
        for cx in -radius..=radius {
            for cz in -radius..=radius {
                if let Err(e) = self.send_chunk(handle, addr, cx, cz).await {
                    tracing::warn!("Failed to send chunk ({}, {}) to {}: {}", cx, cz, addr, e);
                } else {
                    chunk_count += 1;
                }
            }
        }

        tracing::debug!("Sent {} initial chunks to {}", chunk_count, addr);

        Ok(())
    }

    async fn send_chunk(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
        cx: i32,
        cz: i32,
    ) -> anyhow::Result<()> {
        let packet = LevelChunkPacket::new(cx, cz);
        let game_packet = GamePacket::new(PacketId::LevelChunk, packet.encode());
        let batch = serialization::BatchPacket::encode(&[game_packet.encode()])?;
        
        handle.send_packet(addr, batch).await?;

        Ok(())
    }

    async fn send_set_time(
        &self,
        handle: &foxengine_network::server::ServerHandle,
        addr: SocketAddr,
        time: i32,
    ) -> anyhow::Result<()> {
        let mut data = BytesMut::new();
        packets::write_varint32(&mut data, time);
        
        let game_packet = GamePacket::new(PacketId::SetTime, data.freeze());
        let batch = serialization::BatchPacket::encode(&[game_packet.encode()])?;
        
        handle.send_packet(addr, batch).await?;

        Ok(())
    }
}

// Helper to get number of CPUs
mod num_cpus {
    pub fn get() -> usize {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
    }
}
