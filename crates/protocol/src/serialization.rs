use bytes::{Bytes, BytesMut, BufMut};
use flate2::write::ZlibEncoder;
use flate2::read::ZlibDecoder;
use flate2::Compression;
use std::io::{Write, Read};
use crate::{Result, ProtocolError, COMPRESSION_THRESHOLD};

/// Batch packet (0xfe) - wrapper for compressed game packets
pub struct BatchPacket;

impl BatchPacket {
    const ID: u8 = 0xfe;

    /// Encode a batch of packets
    pub fn encode(packets: &[Bytes]) -> Result<Bytes> {
        let mut payload = BytesMut::new();
        
        for packet in packets {
            crate::packets::write_varuint32(&mut payload, packet.len() as u32);
            payload.put_slice(packet);
        }

        let compressed = if payload.len() >= COMPRESSION_THRESHOLD {
            Self::compress(&payload)?
        } else {
            payload.freeze()
        };

        let mut result = BytesMut::with_capacity(compressed.len() + 1);
        result.put_u8(Self::ID);
        result.put_slice(&compressed);

        Ok(result.freeze())
    }

    /// Decode a batch packet
    pub fn decode(mut data: Bytes) -> Result<Vec<Bytes>> {
        use bytes::Buf;

        // Skip batch ID if present
        if !data.is_empty() && data[0] == Self::ID {
            data.advance(1);
        }

        // Decompress
        let decompressed = Self::decompress(&data)?;
        
        let mut packets = Vec::new();
        let mut cursor = decompressed.as_ref();

        while !cursor.is_empty() {
            let len = crate::packets::read_varuint32(&mut cursor)
                .ok_or_else(|| ProtocolError::InvalidPacket("Failed to read packet length".to_string()))?;
            
            if cursor.len() < len as usize {
                break;
            }

            let packet = cursor[..len as usize].to_vec();
            cursor = &cursor[len as usize..];
            
            packets.push(Bytes::from(packet));
        }

        Ok(packets)
    }

    fn compress(data: &[u8]) -> Result<Bytes> {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(data)
            .map_err(|e| ProtocolError::Compression(format!("Compression failed: {}", e)))?;
        let compressed = encoder.finish()
            .map_err(|e| ProtocolError::Compression(format!("Compression failed: {}", e)))?;
        Ok(Bytes::from(compressed))
    }

    fn decompress(data: &[u8]) -> Result<Bytes> {
        // Check if data is compressed by looking at zlib magic bytes
        // Zlib data starts with 0x78 followed by compression level info
        if data.len() >= 2 && data[0] == 0x78 && (data[1] == 0x9c || data[1] == 0xda || data[1] == 0x01) {
            // Data is compressed, decompress it
            let mut decoder = ZlibDecoder::new(data);
            let mut decompressed = Vec::new();
            decoder.read_to_end(&mut decompressed)
                .map_err(|e| ProtocolError::Compression(format!("Decompression failed: {}", e)))?;
            Ok(Bytes::from(decompressed))
        } else {
            // Data is not compressed, return as-is
            Ok(Bytes::copy_from_slice(data))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_encode_decode() {
        let packets = vec![
            Bytes::from_static(&[0x01, 0x02, 0x03]),
            Bytes::from_static(&[0x04, 0x05, 0x06]),
        ];

        let encoded = BatchPacket::encode(&packets).unwrap();
        let decoded = BatchPacket::decode(encoded).unwrap();

        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded[0], packets[0]);
        assert_eq!(decoded[1], packets[1]);
    }
}
