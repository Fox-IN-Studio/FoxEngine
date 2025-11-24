#[cfg(test)]
mod tests {
    use crate::packets::*;
    use bytes::BytesMut;

    #[test]
    fn test_packet_id_from_u8() {
        assert_eq!(PacketId::from_u8(0x01), Some(PacketId::Login));
        assert_eq!(PacketId::from_u8(0x02), Some(PacketId::PlayStatus));
        assert_eq!(PacketId::from_u8(0x0b), Some(PacketId::StartGame));
        assert_eq!(PacketId::from_u8(0xc1), Some(PacketId::RequestNetworkSettings));
        assert_eq!(PacketId::from_u8(0xff), None);
    }

    #[test]
    fn test_play_status_packet() {
        let packet = PlayStatusPacket::new(PlayStatus::LoginSuccess);
        let data = packet.encode();
        
        assert_eq!(data.len(), 4);
        assert_eq!(i32::from_le_bytes([data[0], data[1], data[2], data[3]]), 0);
    }

    #[test]
    fn test_network_settings_packet() {
        let packet = NetworkSettingsPacket::new(256);
        let data = packet.encode();
        
        assert!(data.len() >= 8);
        // Check compression threshold and algorithm (zlib = 1)
        let threshold = i16::from_le_bytes([data[0], data[1]]);
        assert_eq!(threshold, 256);
        let algo = u16::from_le_bytes([data[2], data[3]]);
        assert_eq!(algo, 1);
    }

    #[test]
    fn test_resource_packs_info_packet() {
        let packet = ResourcePacksInfoPacket::new();
        let data = packet.encode();
        
        assert!(data.len() >= 3);
        assert_eq!(data[0], 0); // must_accept = false
        assert_eq!(data[1], 0); // has_scripts = false
        assert_eq!(data[2], 0); // force_accept = false
    }

    #[test]
    fn test_game_packet_encode_decode() {
        let test_data = bytes::Bytes::from_static(&[0x01, 0x02, 0x03]);
        let packet = GamePacket::new(PacketId::Login, test_data.clone());
        
        let encoded = packet.encode();
        assert_eq!(encoded[0], PacketId::Login as u8);
        assert_eq!(&encoded[1..], &test_data[..]);
        
        let decoded = GamePacket::decode(encoded).unwrap();
        assert_eq!(decoded.id, PacketId::Login as u8);
        assert_eq!(decoded.data, test_data);
    }

    #[test]
    fn test_varint_write_read() {
        let mut buf = BytesMut::new();
        
        // Test various values
        write_varuint32(&mut buf, 0);
        write_varuint32(&mut buf, 127);
        write_varuint32(&mut buf, 128);
        write_varuint32(&mut buf, 255);
        write_varuint32(&mut buf, 12345);
        
        let mut slice = &buf[..];
        assert_eq!(read_varuint32(&mut slice), Some(0));
        assert_eq!(read_varuint32(&mut slice), Some(127));
        assert_eq!(read_varuint32(&mut slice), Some(128));
        assert_eq!(read_varuint32(&mut slice), Some(255));
        assert_eq!(read_varuint32(&mut slice), Some(12345));
    }

    #[test]
    fn test_string_write_read() {
        let mut buf = BytesMut::new();
        let test_string = "FoxEngine Test";
        
        write_string(&mut buf, test_string);
        
        let mut slice = &buf[..];
        let read_back = read_string(&mut slice);
        
        assert_eq!(read_back, Some(test_string.to_string()));
    }

    #[test]
    fn test_start_game_packet() {
        let packet = StartGamePacket::new(1, 100);
        let data = packet.encode();
        
        // Should have reasonable size
        assert!(data.len() > 50);
        assert!(data.len() < 2000);
    }

    #[test]
    fn test_level_chunk_packet() {
        let packet = LevelChunkPacket::new(0, 0);
        let data = packet.encode();
        
        // Should contain biome data (256 bytes) + other fields
        assert!(data.len() >= 256);
    }

    #[test]
    fn test_protocol_constants() {
        assert_eq!(crate::PROTOCOL_VERSION, 860);
        assert_eq!(crate::MINECRAFT_VERSION, "1.21.124");
        assert_eq!(crate::COMPRESSION_THRESHOLD, 256);
    }

    #[test]
    fn test_creative_content_packet() {
        let packet = CreativeContentPacket::new();
        let data = packet.encode();
        
        // Should be minimal (just count = 0)
        assert!(data.len() <= 10);
    }

    #[test]
    fn test_available_commands_packet() {
        let packet = AvailableCommandsPacket::new();
        let data = packet.encode();
        
        // Should have multiple empty lists
        assert!(data.len() >= 6);
    }

    #[test]
    fn test_biome_definition_list_packet() {
        let packet = BiomeDefinitionListPacket;
        let data = packet.encode();
        
        // Should be a minimal NBT compound
        assert!(data.len() >= 4);
        assert_eq!(data[0], 0x0a); // NBT Compound tag
    }
}
