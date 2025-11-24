use bytes::{Bytes, BytesMut, Buf, BufMut};
use crate::Result;

/// Bedrock packet IDs
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketId {
    Login = 0x01,
    PlayStatus = 0x02,
    ServerToClientHandshake = 0x03,
    ClientToServerHandshake = 0x04,
    Disconnect = 0x05,
    ResourcePacksInfo = 0x06,
    ResourcePackStack = 0x07,
    ResourcePackClientResponse = 0x08,
    Text = 0x09,
    SetTime = 0x0a,
    StartGame = 0x0b,
    AddPlayer = 0x0c,
    AddEntity = 0x0d,
    RemoveEntity = 0x0e,
    AddItemEntity = 0x0f,
    TakeItemEntity = 0x11,
    MoveEntity = 0x12,
    MovePlayer = 0x13,
    UpdateBlock = 0x15,
    LevelEvent = 0x19,
    BlockEvent = 0x1a,
    EntityEvent = 0x1b,
    MobEffect = 0x1c,
    UpdateAttributes = 0x1d,
    InventoryTransaction = 0x1e,
    MobEquipment = 0x1f,
    Interact = 0x21,
    BlockPickRequest = 0x22,
    EntityPickRequest = 0x23,
    PlayerAction = 0x24,
    HurtArmor = 0x26,
    SetEntityData = 0x27,
    SetEntityMotion = 0x28,
    Animate = 0x2c,
    Respawn = 0x2d,
    ContainerOpen = 0x2e,
    ContainerClose = 0x2f,
    PlayerHotbar = 0x30,
    InventoryContent = 0x31,
    InventorySlot = 0x32,
    ContainerSetData = 0x33,
    CraftingData = 0x34,
    CraftingEvent = 0x35,
    AdventureSettings = 0x37,
    LevelChunk = 0x3a,
    SetCommandsEnabled = 0x3b,
    SetDifficulty = 0x3c,
    ChangeDimension = 0x3d,
    SetPlayerGameType = 0x3e,
    PlayerList = 0x3f,
    RequestChunkRadius = 0x45,
    ChunkRadiusUpdated = 0x46,
    GameRulesChanged = 0x48,
    BossEvent = 0x4a,
    AvailableCommands = 0x4c,
    CommandRequest = 0x4d,
    UpdateTrade = 0x50,
    ResourcePackDataInfo = 0x52,
    ResourcePackChunkData = 0x53,
    Transfer = 0x55,
    SetTitle = 0x58,
    NetworkChunkPublisherUpdate = 0x79,
    BiomeDefinitionList = 0x7a,
    LevelSoundEvent = 0x7b,
    NetworkSettings = 0x8f,
    CreativeContent = 0x91,
    SetLocalPlayerAsInitialized = 0x71,
    RequestNetworkSettings = 0xc1,
}

impl PacketId {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x01 => Some(Self::Login),
            0x02 => Some(Self::PlayStatus),
            0x03 => Some(Self::ServerToClientHandshake),
            0x04 => Some(Self::ClientToServerHandshake),
            0x05 => Some(Self::Disconnect),
            0x06 => Some(Self::ResourcePacksInfo),
            0x07 => Some(Self::ResourcePackStack),
            0x08 => Some(Self::ResourcePackClientResponse),
            0x09 => Some(Self::Text),
            0x0a => Some(Self::SetTime),
            0x0b => Some(Self::StartGame),
            0x13 => Some(Self::MovePlayer),
            0x24 => Some(Self::PlayerAction),
            0x3a => Some(Self::LevelChunk),
            0x45 => Some(Self::RequestChunkRadius),
            0x46 => Some(Self::ChunkRadiusUpdated),
            0x71 => Some(Self::SetLocalPlayerAsInitialized),
            0x79 => Some(Self::NetworkChunkPublisherUpdate),
            0x7a => Some(Self::BiomeDefinitionList),
            0x8f => Some(Self::NetworkSettings),
            0xc1 => Some(Self::RequestNetworkSettings),
            _ => None,
        }
    }
}

/// Play status values
#[repr(i32)]
#[derive(Debug, Clone, Copy)]
pub enum PlayStatus {
    LoginSuccess = 0,
    FailedClient = 1,
    FailedSpawn = 2,
    PlayerSpawn = 3,
    FailedInvalidTenant = 4,
    FailedVanillaEdu = 5,
    FailedEduVanilla = 6,
    FailedServerFull = 7,
}

/// Resource pack response status
#[repr(u8)]
#[derive(Debug, Clone, Copy)]
pub enum ResourcePackStatus {
    None = 0,
    Refused = 1,
    SendPacks = 2,
    HaveAllPacks = 3,
    Completed = 4,
}

/// Game packet wrapper
#[derive(Debug, Clone)]
pub struct GamePacket {
    pub id: u8,
    pub data: Bytes,
}

impl GamePacket {
    pub fn new(id: PacketId, data: Bytes) -> Self {
        Self {
            id: id as u8,
            data,
        }
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(self.data.len() + 1);
        buf.put_u8(self.id);
        buf.put_slice(&self.data);
        buf.freeze()
    }

    pub fn decode(mut data: Bytes) -> Result<Self> {
        if data.is_empty() {
            return Err(crate::ProtocolError::InvalidPacket("Empty packet".to_string()));
        }

        let id = data.get_u8();
        Ok(Self { id, data })
    }
}

/// Play Status packet
pub struct PlayStatusPacket {
    pub status: PlayStatus,
}

impl PlayStatusPacket {
    pub fn new(status: PlayStatus) -> Self {
        Self { status }
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(5);
        buf.put_i32(self.status as i32);
        buf.freeze()
    }
}

/// Network Settings packet
pub struct NetworkSettingsPacket {
    pub compression_threshold: i16,
    pub compression_algorithm: u16,
    pub enable_client_throttle: bool,
    pub client_throttle_threshold: u8,
    pub client_throttle_scalar: f32,
}

impl NetworkSettingsPacket {
    pub fn new(compression_threshold: u16) -> Self {
        Self {
            compression_threshold: compression_threshold as i16,
            compression_algorithm: 1, // Zlib
            enable_client_throttle: false,
            client_throttle_threshold: 0,
            client_throttle_scalar: 0.0,
        }
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(16);
        // Protocol 860: compression_threshold should be positive for the client
        buf.put_i16_le(self.compression_threshold);
        buf.put_u16_le(self.compression_algorithm);
        buf.put_u8(if self.enable_client_throttle { 1 } else { 0 });
        buf.put_u8(self.client_throttle_threshold);
        buf.put_f32_le(self.client_throttle_scalar);
        buf.freeze()
    }
}

/// Resource Packs Info packet
pub struct ResourcePacksInfoPacket {
    pub must_accept: bool,
    pub has_scripts: bool,
    pub force_accept: bool,
}

impl ResourcePacksInfoPacket {
    pub fn new() -> Self {
        Self {
            must_accept: false,
            has_scripts: false,
            force_accept: false,
        }
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(16);
        buf.put_u8(self.must_accept as u8);
        buf.put_u8(self.has_scripts as u8);
        buf.put_u8(self.force_accept as u8);
        
        // Behavior packs count
        buf.put_u16_le(0);
        
        // Resource packs count
        buf.put_u16_le(0);

        buf.freeze()
    }
}

/// Resource Pack Stack packet
pub struct ResourcePackStackPacket {
    pub must_accept: bool,
}

impl ResourcePackStackPacket {
    pub fn new() -> Self {
        Self {
            must_accept: false,
        }
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(32);
        buf.put_u8(self.must_accept as u8);
        
        // Behavior packs count
        buf.put_u32_le(0);
        
        // Resource packs count
        buf.put_u32_le(0);
        
        // Game version
        write_string(&mut buf, crate::MINECRAFT_VERSION);
        
        // Experiments (0 count)
        buf.put_i32_le(0);
        
        // Experiments previously toggled
        buf.put_u8(0);

        buf.freeze()
    }
}

/// Start Game packet (minimal)
pub struct StartGamePacket {
    pub entity_id: i64,
    pub runtime_id: u64,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub spawn_z: f32,
}

impl StartGamePacket {
    pub fn new(entity_id: i64, runtime_id: u64) -> Self {
        Self {
            entity_id,
            runtime_id,
            spawn_x: 0.0,
            spawn_y: 64.0,
            spawn_z: 0.0,
        }
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(512);
        
        write_varint64(&mut buf, self.entity_id);
        write_varuint64(&mut buf, self.runtime_id);
        
        buf.put_i32_le(0); // Player gamemode
        
        buf.put_f32_le(self.spawn_x);
        buf.put_f32_le(self.spawn_y);
        buf.put_f32_le(self.spawn_z);
        
        buf.put_f32_le(0.0); // Pitch
        buf.put_f32_le(0.0); // Yaw
        
        write_varint64(&mut buf, 0); // Seed
        write_varint64(&mut buf, 0); // Biome type
        write_string(&mut buf, "plains"); // Biome name
        write_varint32(&mut buf, 0); // Dimension
        write_varint32(&mut buf, 1); // Generator
        write_varint32(&mut buf, 0); // World gamemode
        write_varint32(&mut buf, 1); // Difficulty
        
        write_varint32(&mut buf, 0); // Spawn X
        write_varuint32(&mut buf, 64); // Spawn Y
        write_varint32(&mut buf, 0); // Spawn Z
        
        buf.put_u8(0); // Achievements disabled
        buf.put_i32_le(0); // Day cycle stop time
        write_varint32(&mut buf, 0); // Education mode
        buf.put_u8(0); // Education features enabled
        write_string(&mut buf, ""); // Education product id
        
        buf.put_f32_le(0.0); // Rain level
        buf.put_f32_le(0.0); // Lightning level
        
        buf.put_u8(0); // Confirmed platform locked
        buf.put_u8(1); // Multiplayer game
        buf.put_u8(1); // Broadcast to LAN
        write_varint32(&mut buf, 4); // Xbox Live broadcast mode
        write_varint32(&mut buf, 4); // Platform broadcast mode
        
        buf.put_u8(1); // Commands enabled
        buf.put_u8(0); // Texture pack required
        
        // Game rules (0 count)
        write_varuint32(&mut buf, 0);
        
        // Experiments (0 count)
        buf.put_i32_le(0);
        buf.put_u8(0); // Experiments previously toggled
        
        buf.put_u8(0); // Bonus chest enabled
        buf.put_u8(0); // Start with map
        
        write_varint32(&mut buf, 1); // Permission level
        
        buf.put_i32_le(8); // Server chunk tick range
        
        buf.put_u8(0); // Locked behavior pack
        buf.put_u8(0); // Locked resource pack
        buf.put_u8(0); // From locked template
        buf.put_u8(0); // MSA gamertags only
        buf.put_u8(0); // From world template
        buf.put_u8(0); // World template option locked
        buf.put_u8(0); // Only spawn V1 villagers
        
        write_string(&mut buf, crate::MINECRAFT_VERSION); // Version
        
        buf.put_i32_le(0); // Limited world width
        buf.put_i32_le(0); // Limited world height
        
        buf.put_u8(0); // Nether type
        
        write_string(&mut buf, ""); // Education shared resource
        
        buf.put_u8(0); // Force experimental gameplay
        
        buf.put_u8(0); // Chat restriction level
        buf.put_u8(0); // Disable player interactions
        
        write_string(&mut buf, ""); // Level ID
        write_string(&mut buf, "FoxEngine World"); // World name
        write_string(&mut buf, ""); // Template content identity
        
        buf.put_u8(0); // Trial
        
        write_varint64(&mut buf, 0); // Server auth movement
        write_varint64(&mut buf, 0); // Rewind history size
        
        buf.put_u8(0); // Server auth block breaking
        
        buf.put_i64_le(0); // Current tick
        
        write_varint32(&mut buf, 0); // Enchantment seed
        
        // Block palette (empty)
        write_varuint32(&mut buf, 0);
        
        // Item states (empty)
        write_varuint32(&mut buf, 0);
        
        write_string(&mut buf, ""); // Multiplayer correlation ID
        
        buf.put_u8(0); // Server auth inventory
        write_string(&mut buf, ""); // Engine version

        buf.freeze()
    }
}

/// Biome Definition List packet (empty)
pub struct BiomeDefinitionListPacket;

impl BiomeDefinitionListPacket {
    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(16);
        // Empty NBT compound
        buf.put_u8(0x0a); // Compound tag
        buf.put_u16(0); // Empty name
        buf.put_u8(0x00); // End tag
        buf.freeze()
    }
}

/// Creative Content packet (empty list)
pub struct CreativeContentPacket;

impl CreativeContentPacket {
    pub fn new() -> Self {
        Self
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(4);
        // Empty creative items list
        write_varuint32(&mut buf, 0);
        buf.freeze()
    }
}

/// Available Commands packet (empty list)
pub struct AvailableCommandsPacket;

impl AvailableCommandsPacket {
    pub fn new() -> Self {
        Self
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(16);
        // Empty enum values
        write_varuint32(&mut buf, 0);
        // Empty suffixes
        write_varuint32(&mut buf, 0);
        // Empty enums
        write_varuint32(&mut buf, 0);
        // Empty commands
        write_varuint32(&mut buf, 0);
        // Empty soft enums
        write_varuint32(&mut buf, 0);
        // Empty constraints
        write_varuint32(&mut buf, 0);
        buf.freeze()
    }
}

/// Network Chunk Publisher Update packet
pub struct NetworkChunkPublisherUpdatePacket {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub radius: u32,
}

impl NetworkChunkPublisherUpdatePacket {
    pub fn new(x: i32, y: i32, z: i32, radius: u32) -> Self {
        Self { x, y, z, radius }
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(16);
        write_varint32(&mut buf, self.x);
        write_varuint32(&mut buf, self.y as u32);
        write_varint32(&mut buf, self.z);
        write_varuint32(&mut buf, self.radius);
        buf.freeze()
    }
}

/// Level Chunk packet (sends all-air chunks)
pub struct LevelChunkPacket {
    pub chunk_x: i32,
    pub chunk_z: i32,
}

impl LevelChunkPacket {
    pub fn new(chunk_x: i32, chunk_z: i32) -> Self {
        Self { chunk_x, chunk_z }
    }

    pub fn encode(&self) -> Bytes {
        let mut buf = BytesMut::with_capacity(1024);
        
        // Chunk coordinates
        write_varint32(&mut buf, self.chunk_x);
        write_varint32(&mut buf, self.chunk_z);
        
        // Dimension (0 = overworld)
        write_varint32(&mut buf, 0);
        
        // Sub-chunk count (0 = all air, faster)
        write_varuint32(&mut buf, 0);
        
        // Cache enabled (false)
        buf.put_u8(0);
        
        // Chunk data - biomes only (256 bytes for 16x16 columns)
        for _ in 0..256 {
            buf.put_u8(1); // Plains biome
        }
        
        // Border blocks (1 byte)
        buf.put_u8(0);
        
        buf.freeze()
    }
}

// Helper functions

pub fn write_string(buf: &mut BytesMut, s: &str) {
    write_varuint32(buf, s.len() as u32);
    buf.put_slice(s.as_bytes());
}

pub fn write_varint32(buf: &mut BytesMut, value: i32) {
    write_varuint32(buf, ((value << 1) ^ (value >> 31)) as u32);
}

pub fn write_varint64(buf: &mut BytesMut, value: i64) {
    write_varuint64(buf, ((value << 1) ^ (value >> 63)) as u64);
}

pub fn write_varuint32(buf: &mut BytesMut, mut value: u32) {
    loop {
        let mut temp = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            temp |= 0x80;
        }
        buf.put_u8(temp);
        if value == 0 {
            break;
        }
    }
}

pub fn write_varuint64(buf: &mut BytesMut, mut value: u64) {
    loop {
        let mut temp = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            temp |= 0x80;
        }
        buf.put_u8(temp);
        if value == 0 {
            break;
        }
    }
}

pub fn read_varuint32(buf: &mut &[u8]) -> Option<u32> {
    let mut result = 0u32;
    let mut shift = 0;
    
    loop {
        if buf.is_empty() || shift >= 35 {
            return None;
        }
        
        let byte = buf.get_u8();
        result |= ((byte & 0x7f) as u32) << shift;
        
        if (byte & 0x80) == 0 {
            return Some(result);
        }
        
        shift += 7;
    }
}

pub fn read_string(buf: &mut &[u8]) -> Option<String> {
    let len = read_varuint32(buf)? as usize;
    
    if buf.len() < len {
        return None;
    }
    
    let bytes = &buf[..len];
    buf.advance(len);
    
    String::from_utf8(bytes.to_vec()).ok()
}
