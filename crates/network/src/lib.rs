pub mod raknet;
pub mod server;
mod packet_pool;
#[cfg(test)]
mod tests;

pub use server::NetworkServer;
pub use raknet::{RakNetSocket, ConnectionState};

use std::net::SocketAddr;
use bytes::Bytes;

/// Network event emitted by the server
#[derive(Debug, Clone)]
pub enum NetworkEvent {
    /// New client connected
    Connected {
        addr: SocketAddr,
        client_guid: u64,
    },
    /// Client disconnected
    Disconnected {
        addr: SocketAddr,
    },
    /// Received game packet from client
    Packet {
        addr: SocketAddr,
        data: Bytes,
    },
}

/// Result type for network operations
pub type Result<T> = std::result::Result<T, NetworkError>;

#[derive(Debug, thiserror::Error)]
pub enum NetworkError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Invalid packet: {0}")]
    InvalidPacket(String),
    
    #[error("Connection closed")]
    ConnectionClosed,
    
    #[error("Timeout")]
    Timeout,
}
