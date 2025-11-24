pub mod packets;
pub mod login;
pub mod serialization;
#[cfg(test)]
mod tests;

pub use packets::*;
pub use login::{LoginHandler, LoginResult};
pub use serialization::*;

/// Minecraft Bedrock protocol version
/// Protocol 860 matches Minecraft Bedrock 1.21.124
pub const PROTOCOL_VERSION: i32 = 860;
pub const MINECRAFT_VERSION: &str = "1.21.124";

/// Packet compression threshold
pub const COMPRESSION_THRESHOLD: usize = 256;

/// Result type for protocol operations
pub type Result<T> = std::result::Result<T, ProtocolError>;

#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Invalid packet: {0}")]
    InvalidPacket(String),
    
    #[error("Compression error: {0}")]
    Compression(String),
    
    #[error("Encryption error: {0}")]
    Encryption(String),
    
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
}
