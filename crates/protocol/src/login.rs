use bytes::{Bytes, Buf};
use crate::{Result, ProtocolError, packets::*};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct LoginHandler;

#[derive(Debug, Clone)]
pub struct LoginResult {
    pub username: String,
    pub uuid: String,
    pub xuid: String,
}

impl LoginHandler {
    pub fn new() -> Self {
        Self
    }

    /// Handle login packet
    pub fn handle_login(&self, mut data: Bytes) -> Result<LoginResult> {
        // Skip packet ID if present
        if !data.is_empty() && data[0] == 0x01 {
            data.advance(1);
        }

        // Read protocol version
        let protocol = read_varint32(&mut data.as_ref())
            .ok_or_else(|| ProtocolError::InvalidPacket("Failed to read protocol".to_string()))?;
        
        tracing::debug!("Login protocol version: {}", protocol);

        // Read login data length
        let login_data_len = read_varuint32(&mut data.as_ref())
            .ok_or_else(|| ProtocolError::InvalidPacket("Failed to read login data length".to_string()))?;
        
        tracing::debug!("Login data length: {} bytes, remaining: {} bytes", login_data_len, data.len());
        
        if login_data_len == 0 || data.is_empty() {
            // Pour les protocoles modernes (1.20+), ceci peut être normal
            // Le client attend NetworkSettings d'abord
            tracing::warn!("Empty login data - client likely waiting for NetworkSettings (modern protocol)");
            return Err(ProtocolError::InvalidPacket("Login data is empty - send NetworkSettings first".to_string()));
        }
        
        if data.len() < login_data_len as usize {
            return Err(ProtocolError::InvalidPacket(format!("Invalid login data length: expected {}, got {}", login_data_len, data.len())));
        }

        // Extract login data
        let login_data = data[..login_data_len as usize].to_vec();
        data.advance(login_data_len as usize);
        
        tracing::debug!("Login data (first 100 bytes): {:?}", &login_data[..login_data.len().min(100)]);

        // Parse chain data
        let chain_data: ChainData = serde_json::from_slice(&login_data)
            .map_err(|e| ProtocolError::InvalidPacket(format!("Failed to parse chain data: {}", e)))?;

        // Decode JWT tokens (simplified - no validation for now)
        let mut username = String::from("Player");
        let mut uuid = String::from("00000000-0000-0000-0000-000000000000");
        let mut xuid = String::from("0");

        for token in &chain_data.chain {
            if let Ok(decoded) = Self::decode_jwt_payload(token) {
                if let Ok(claims) = serde_json::from_str::<JwtClaims>(&decoded) {
                    if let Some(extra_data) = claims.extra_data {
                        if let Some(name) = extra_data.display_name {
                            username = name;
                        }
                        if let Some(id) = extra_data.identity {
                            uuid = id;
                        }
                        if let Some(xid) = extra_data.xuid {
                            xuid = xid;
                        }
                    }
                }
            }
        }

        tracing::info!("Player login: {} ({})", username, uuid);

        Ok(LoginResult {
            username,
            uuid,
            xuid,
        })
    }

    fn decode_jwt_payload(token: &str) -> Result<String> {
        use base64::Engine;
        use base64::engine::general_purpose::URL_SAFE_NO_PAD;
        
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err(ProtocolError::AuthFailed("Invalid JWT format".to_string()));
        }

        let payload = URL_SAFE_NO_PAD.decode(parts[1])
            .map_err(|e| ProtocolError::AuthFailed(format!("Failed to decode JWT: {}", e)))?;

        String::from_utf8(payload)
            .map_err(|e| ProtocolError::AuthFailed(format!("Invalid UTF-8 in JWT: {}", e)))
    }
}

fn read_varint32(buf: &mut &[u8]) -> Option<i32> {
    let value = read_varuint32(buf)?;
    Some(((value >> 1) as i32) ^ -((value & 1) as i32))
}

#[derive(Debug, Deserialize, Serialize)]
struct ChainData {
    chain: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct JwtClaims {
    #[serde(rename = "extraData")]
    extra_data: Option<ExtraData>,
}

#[derive(Debug, Deserialize, Serialize)]
struct ExtraData {
    #[serde(rename = "displayName")]
    display_name: Option<String>,
    identity: Option<String>,
    #[serde(rename = "XUID")]
    xuid: Option<String>,
}
