use bytes::{Bytes, BytesMut, Buf, BufMut};
use std::net::SocketAddr;
use std::sync::Arc;
use parking_lot::RwLock;
use std::collections::{HashMap, hash_map::Entry};

/// RakNet magic bytes
pub const RAKNET_MAGIC: [u8; 16] = [
    0x00, 0xff, 0xff, 0x00, 0xfe, 0xfe, 0xfe, 0xfe,
    0xfd, 0xfd, 0xfd, 0xfd, 0x12, 0x34, 0x56, 0x78,
];

/// RakNet packet IDs
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RakNetPacketId {
    ConnectedPing = 0x00,
    ConnectedPong = 0x03,
    UnconnectedPing = 0x01,
    UnconnectedPong = 0x1c,
    OpenConnectionRequest1 = 0x05,
    OpenConnectionReply1 = 0x06,
    OpenConnectionRequest2 = 0x07,
    OpenConnectionReply2 = 0x08,
    ConnectionRequest = 0x09,
    ConnectionRequestAccepted = 0x10,
    NewIncomingConnection = 0x13,
    DisconnectNotification = 0x15,
    Ack = 0xc0,
    FrameSetPacket = 0x80, // 0x80-0x8f are frame sets
}

impl RakNetPacketId {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x00 => Some(Self::ConnectedPing),
            0x03 => Some(Self::ConnectedPong),
            0x01 => Some(Self::UnconnectedPing),
            0x1c => Some(Self::UnconnectedPong),
            0x05 => Some(Self::OpenConnectionRequest1),
            0x06 => Some(Self::OpenConnectionReply1),
            0x07 => Some(Self::OpenConnectionRequest2),
            0x08 => Some(Self::OpenConnectionReply2),
            0x09 => Some(Self::ConnectionRequest),
            0x10 => Some(Self::ConnectionRequestAccepted),
            0x13 => Some(Self::NewIncomingConnection),
            0x15 => Some(Self::DisconnectNotification),
            0xc0 => Some(Self::Ack),
            0x80..=0x8f => Some(Self::FrameSetPacket),
            _ => None,
        }
    }
}

/// Connection state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Unconnected,
    Connecting1,
    Connecting2,
    Connected,
}

/// Connection info
#[derive(Clone)]
pub struct Connection {
    pub addr: SocketAddr,
    pub state: ConnectionState,
    pub client_guid: u64,
    pub mtu_size: u16,
    pub sequence_number: u32,
    pub receive_sequence: u32,
    pub reliable_frame_index: u32,
    pub game_started: bool,
    split_packets: HashMap<u16, SplitPacket>,
}

impl Connection {
    pub fn new(addr: SocketAddr, client_guid: u64, mtu_size: u16) -> Self {
        Self {
            addr,
            state: ConnectionState::Unconnected,
            client_guid,
            mtu_size,
            sequence_number: 0,
            receive_sequence: 0,
            reliable_frame_index: 0,
            game_started: false,
            split_packets: HashMap::new(),
        }
    }
}

#[derive(Clone, Debug)]
struct SplitPacket {
    count: u32,
    received: u32,
    fragments: Vec<Option<Vec<u8>>>,
}

impl SplitPacket {
    fn new(count: u32) -> Self {
        let capacity = count as usize;
        Self {
            count,
            received: 0,
            fragments: vec![None; capacity],
        }
    }

    fn insert(&mut self, index: u32, data: Vec<u8>) {
        let idx = index as usize;
        if idx >= self.fragments.len() {
            self.fragments.resize(idx + 1, None);
        }

        if self.fragments[idx].is_none() {
            self.fragments[idx] = Some(data);
            self.received += 1;
        }
    }

    fn is_complete(&self) -> bool {
        self.received == self.count && self.fragments.iter().all(|f| f.is_some())
    }

    fn assemble(&self) -> Vec<u8> {
        let mut result = Vec::new();
        for fragment in &self.fragments {
            if let Some(data) = fragment {
                result.extend_from_slice(data);
            } else {
                // Should not happen if is_complete() is true, but guard anyway
                break;
            }
        }
        result
    }
}

/// RakNet socket handler
pub struct RakNetSocket {
    server_guid: u64,
    connections: Arc<RwLock<HashMap<SocketAddr, Connection>>>,
}

impl RakNetSocket {
    pub fn new(server_guid: u64) -> Self {
        Self {
            server_guid,
            connections: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn get_server_guid(&self) -> u64 {
        self.server_guid
    }

    pub fn add_connection(&self, addr: SocketAddr, client_guid: u64, mtu_size: u16) {
        let mut conns = self.connections.write();
        // Only add if it doesn't exist yet to preserve sequence numbers
        conns.entry(addr).or_insert_with(|| Connection::new(addr, client_guid, mtu_size));
    }

    pub fn update_connection_state(&self, addr: &SocketAddr, state: ConnectionState) {
        let mut conns = self.connections.write();
        if let Some(conn) = conns.get_mut(addr) {
            conn.state = state;
        }
    }

    pub fn remove_connection(&self, addr: &SocketAddr) {
        let mut conns = self.connections.write();
        conns.remove(addr);
    }

    pub fn get_connection(&self, addr: &SocketAddr) -> Option<Connection> {
        let conns = self.connections.read();
        conns.get(addr).cloned()
    }

    pub fn mark_game_started(&self, addr: &SocketAddr) {
        let mut conns = self.connections.write();
        if let Some(conn) = conns.get_mut(addr) {
            conn.game_started = true;
        }
    }

    /// Handle unconnected ping
    pub fn handle_unconnected_ping(&self, data: &[u8]) -> Option<Bytes> {
        if data.len() < 25 {
            return None;
        }

        let mut cursor = &data[1..]; // Skip packet ID
        let time = cursor.get_u64();
        
        // Verify magic
        if &cursor[..16] != &RAKNET_MAGIC {
            return None;
        }
        cursor.advance(16);

        // Build pong response
        let mut response = BytesMut::with_capacity(256);
        response.put_u8(RakNetPacketId::UnconnectedPong as u8);
        response.put_u64(time);
        response.put_u64(self.server_guid);
        response.put_slice(&RAKNET_MAGIC);
        
        // Server info string (MCPE format)
        let server_info = format!(
            "MCPE;FoxEngine;860;1.21.124;0;10;{};FoxEngine Server;Survival;1;19132;19133;",
            self.server_guid
        );
        response.put_u16(server_info.len() as u16);
        response.put_slice(server_info.as_bytes());

        Some(response.freeze())
    }

    /// Handle open connection request 1
    pub fn handle_open_connection_request1(&self, data: &[u8]) -> Option<Bytes> {
        if data.len() < 18 {
            return None;
        }

        let mut cursor = &data[1..];
        
        // Verify magic
        if &cursor[..16] != &RAKNET_MAGIC {
            return None;
        }
        cursor.advance(16);

        let protocol_version = cursor.get_u8();
        let mtu_size = data.len() as u16;

        tracing::debug!("Open connection request 1: protocol={}, mtu={}", protocol_version, mtu_size);

        // Build reply
        let mut response = BytesMut::with_capacity(28);
        response.put_u8(RakNetPacketId::OpenConnectionReply1 as u8);
        response.put_slice(&RAKNET_MAGIC);
        response.put_u64(self.server_guid);
        response.put_u8(0); // Security disabled
        response.put_u16(mtu_size.min(1400));

        Some(response.freeze())
    }

    /// Handle open connection request 2
    pub fn handle_open_connection_request2(&self, data: &[u8], addr: SocketAddr) -> Option<Bytes> {
        if data.len() < 34 {
            return None;
        }

        let mut cursor = &data[1..];
        
        // Verify magic
        if &cursor[..16] != &RAKNET_MAGIC {
            return None;
        }
        cursor.advance(16);

        let _server_addr_len = cursor.get_u8();
        // Skip server address parsing for now
        cursor.advance(6); // IPv4: 1 byte family + 4 bytes IP + 2 bytes port

        let mtu_size = cursor.get_u16();
        let client_guid = cursor.get_u64();

        tracing::debug!("Open connection request 2: client_guid={}, mtu={}", client_guid, mtu_size);

        // Add connection
        self.add_connection(addr, client_guid, mtu_size);
        self.update_connection_state(&addr, ConnectionState::Connecting2);

        // Build reply
        let mut response = BytesMut::with_capacity(128);
        response.put_u8(RakNetPacketId::OpenConnectionReply2 as u8);
        response.put_slice(&RAKNET_MAGIC);
        response.put_u64(self.server_guid);
        
        // Client address
        response.put_u8(4); // IPv4
        match addr {
            SocketAddr::V4(v4) => {
                for byte in v4.ip().octets() {
                    response.put_u8(!byte); // Inverted
                }
                response.put_u16(v4.port()); // Big-endian (default for put_u16)
            }
            SocketAddr::V6(_) => {
                response.put_u32(0);
                response.put_u16(addr.port());
            }
        }
        
        response.put_u16(mtu_size.min(1400));
        response.put_u8(0); // Encryption disabled

        Some(response.freeze())
    }

    /// Handle connection request (inside frame set)
    pub fn handle_connection_request(&self, data: &[u8], addr: &SocketAddr) -> Option<Bytes> {
        if data.len() < 18 {
            return None;
        }

        let mut cursor = &data[1..];
        let client_guid = cursor.get_u64();
        let time = cursor.get_u64();
        let _use_encryption = cursor.get_u8();

        tracing::debug!("Connection request from client_guid={}", client_guid);

        // Check if connection exists
        if !self.connections.read().contains_key(addr) {
            tracing::error!("Connection not found for {} when handling ConnectionRequest", addr);
            return None;
        }

        self.update_connection_state(addr, ConnectionState::Connected);

        // Build connection request accepted
        let mut response = BytesMut::with_capacity(128);
        response.put_u8(RakNetPacketId::ConnectionRequestAccepted as u8);
        
        // Client address  
        response.put_u8(4); // IPv4
        match addr {
            SocketAddr::V4(v4) => {
                let ip_bytes = v4.ip().octets();
                response.put_slice(&ip_bytes); // NOT inverted for ConnectionRequestAccepted
                response.put_u16(v4.port()); // Big-endian port
            }
            SocketAddr::V6(_) => {
                response.put_u32(0);
                response.put_u16(addr.port());
            }
        }
        
        response.put_u16(0); // System index
        
        // Internal IDs (10 addresses) - 20 system addresses
        for _ in 0..20 {
            response.put_u8(4); // IPv4
            response.put_u32(0); // 0.0.0.0
            response.put_u16(0); // Port 0
        }
        
        response.put_u64(time); // Request time
        response.put_u64(current_time_millis()); // Response time

        Some(response.freeze())
    }

    /// Encode frame set packet
    pub fn encode_frame_set(&self, addr: &SocketAddr, data: Bytes, reliable: bool) -> Option<Bytes> {
        let mut conns = self.connections.write();
        let conn = match conns.get_mut(addr) {
            Some(c) => c,
            None => {
                tracing::error!("Connection not found for {} in encode_frame_set", addr);
                return None;
            }
        };

        let mut packet = BytesMut::with_capacity(data.len() + 32);
        
        // Frame set header
        packet.put_u8(0x80); // Frame set packet ID
        packet.put_u24_le(conn.sequence_number); // Sequence number (24-bit little-endian)
        conn.sequence_number += 1;

        // Frame header
        let flags = if reliable { 0x40 } else { 0x00 }; // Reliable flag
        packet.put_u8(flags);
        
        let length_in_bits = (data.len() * 8) as u16;
        packet.put_u16(length_in_bits);
        
        if reliable {
            packet.put_u24_le(conn.reliable_frame_index);
            conn.reliable_frame_index += 1;
        }

        // Frame body
        packet.put_slice(&data);

        Some(packet.freeze())
    }

    /// Decode frame set packet and return sequence number
    pub fn decode_frame_set(&self, data: &[u8], addr: &SocketAddr) -> (u32, Vec<Bytes>) {
        if data.len() < 4 {
            return (0, Vec::new());
        }

        let mut conns = self.connections.write();
        let conn = match conns.get_mut(addr) {
            Some(c) => c,
            None => return (0, Vec::new()),
        };

        let mut cursor = &data[1..]; // Skip packet ID
        let sequence = read_u24_le(&mut cursor);

        let mut frames = Vec::new();

        while cursor.len() >= 3 {
            let flags = cursor.get_u8();
            let length_bits = cursor.get_u16();
            let length_bytes = (length_bits / 8) as usize + if length_bits % 8 > 0 { 1 } else { 0 };

            let mut split_info = None;

            // Reliable index (3 bytes) if 0x40 is set
            if (flags & 0x40) != 0 && cursor.len() >= 3 {
                let _reliable_index = read_u24_le(&mut cursor);
            }

            // Sequenced index (3 bytes) if 0x20 is set
            if (flags & 0x20) != 0 && cursor.len() >= 3 {
                let _sequenced_index = read_u24_le(&mut cursor);
            }

            // Ordered: ordered index (3 bytes) + ordered channel (1 byte) if 0x10 is set
            if (flags & 0x10) != 0 {
                if cursor.len() >= 3 {
                    let _ordered_index = read_u24_le(&mut cursor);
                }
                if cursor.len() >= 1 {
                    let _ordered_channel = cursor.get_u8();
                }
            }

            // Split packet metadata if 0x08 is set
            if (flags & 0x08) != 0 {
                if cursor.len() < 10 {
                    break;
                }
                let split_count = cursor.get_u32();
                let split_id = cursor.get_u16();
                let split_index = cursor.get_u32();
                split_info = Some((split_id, split_count, split_index));
            }

            if cursor.len() < length_bytes {
                break;
            }

            let frame_data = cursor[..length_bytes].to_vec();
            cursor.advance(length_bytes);

            if let Some((split_id, split_count, split_index)) = split_info {
                tracing::trace!(
                    "Split packet fragment: addr={}, split_id={}, split_count={}, split_index={}, length={}",
                    addr,
                    split_id,
                    split_count,
                    split_index,
                    frame_data.len()
                );
                let assembled = match conn.split_packets.entry(split_id) {
                    Entry::Occupied(mut occ) => {
                        let entry = occ.get_mut();
                        entry.insert(split_index, frame_data);
                        if entry.is_complete() {
                            tracing::trace!(
                                "Split packet complete: addr={}, split_id={}, total_length={}",
                                addr,
                                split_id,
                                entry.fragments.iter().map(|f| f.as_ref().map(|d| d.len()).unwrap_or(0)).sum::<usize>()
                            );
                            let assembled = entry.assemble();
                            occ.remove();
                            Some(assembled)
                        } else {
                            None
                        }
                    }
                    Entry::Vacant(vac) => {
                        let mut split = SplitPacket::new(split_count);
                        split.insert(split_index, frame_data);
                        if split.is_complete() {
                            Some(split.assemble())
                        } else {
                            vac.insert(split);
                            None
                        }
                    }
                };

                if let Some(bytes) = assembled {
                    tracing::trace!(
                        "Pushing reassembled frame: addr={}, total_length={}, first_byte={:02x}",
                        addr,
                        bytes.len(),
                        if bytes.is_empty() { 0 } else { bytes[0] }
                    );
                    frames.push(Bytes::from(bytes));
                }
            } else {
                tracing::trace!(
                    "Pushing frame: addr={}, length={}, first_byte={:02x}",
                    addr,
                    frame_data.len(),
                    if frame_data.is_empty() { 0 } else { frame_data[0] }
                );
                frames.push(Bytes::from(frame_data));
            }
        }

        (sequence, frames)
    }

    /// Create ACK packet for received sequence numbers
    pub fn create_ack(&self, sequence: u32) -> Bytes {
        let mut ack = BytesMut::with_capacity(32);
        ack.put_u8(0xC0); // ACK packet ID
        ack.put_u16(1); // Record count (1 record)
        ack.put_u8(0); // Single (0 = single, 1 = range)
        ack.put_u24_le(sequence); // Sequence number
        ack.freeze()
    }
}

fn read_u24_le(cursor: &mut &[u8]) -> u32 {
    let b1 = cursor.get_u8() as u32;
    let b2 = cursor.get_u8() as u32;
    let b3 = cursor.get_u8() as u32;
    b1 | (b2 << 8) | (b3 << 16)
}

trait BufMutExt {
    fn put_u24_le(&mut self, value: u32);
}

impl BufMutExt for BytesMut {
    fn put_u24_le(&mut self, value: u32) {
        self.put_u8((value & 0xff) as u8);
        self.put_u8(((value >> 8) & 0xff) as u8);
        self.put_u8(((value >> 16) & 0xff) as u8);
    }
}

fn current_time_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
