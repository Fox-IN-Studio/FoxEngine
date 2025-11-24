#[cfg(test)]
mod tests {
    use crate::raknet::*;
    use crate::NetworkEvent;
    use bytes::{BytesMut, BufMut};

    #[test]
    fn test_raknet_magic() {
        assert_eq!(RAKNET_MAGIC.len(), 16);
        assert_eq!(RAKNET_MAGIC[0], 0x00);
        assert_eq!(RAKNET_MAGIC[15], 0x78);
    }

    #[test]
    fn test_packet_id_from_u8() {
        assert_eq!(RakNetPacketId::from_u8(0x01), Some(RakNetPacketId::UnconnectedPing));
        assert_eq!(RakNetPacketId::from_u8(0x1c), Some(RakNetPacketId::UnconnectedPong));
        assert_eq!(RakNetPacketId::from_u8(0x05), Some(RakNetPacketId::OpenConnectionRequest1));
        assert_eq!(RakNetPacketId::from_u8(0x80), Some(RakNetPacketId::FrameSetPacket));
        assert_eq!(RakNetPacketId::from_u8(0x8f), Some(RakNetPacketId::FrameSetPacket));
        assert_eq!(RakNetPacketId::from_u8(0xff), None);
    }

    #[test]
    fn test_connection_state() {
        let addr = "127.0.0.1:19132".parse().unwrap();
        let conn = Connection::new(addr, 12345, 1400);
        
        assert_eq!(conn.state, ConnectionState::Unconnected);
        assert_eq!(conn.client_guid, 12345);
        assert_eq!(conn.mtu_size, 1400);
        assert_eq!(conn.sequence_number, 0);
        assert!(!conn.game_started);
    }

    #[test]
    fn test_raknet_socket_creation() {
        let server_guid = 9876543210;
        let socket = RakNetSocket::new(server_guid);
        assert_eq!(socket.get_server_guid(), server_guid);
    }

    #[test]
    fn test_handle_unconnected_ping() {
        let socket = RakNetSocket::new(12345);
        
        let mut data = BytesMut::new();
        data.put_u8(0x01); // UnconnectedPing
        data.put_u64(1234567890); // Time
        data.put_slice(&RAKNET_MAGIC);
        data.put_u64(99999); // Client GUID
        
        let response = socket.handle_unconnected_ping(&data);
        assert!(response.is_some());
        
        let response = response.unwrap();
        assert!(response.len() > 30);
        assert_eq!(response[0], 0x1c); // UnconnectedPong
    }

    #[test]
    fn test_handle_open_connection_request1() {
        let socket = RakNetSocket::new(12345);
        
        let mut data = BytesMut::new();
        data.put_u8(0x05); // OpenConnectionRequest1
        data.put_slice(&RAKNET_MAGIC);
        data.put_u8(11); // Protocol version
        // Padding to determine MTU
        data.resize(512, 0);
        
        let response = socket.handle_open_connection_request1(&data);
        assert!(response.is_some());
        
        let response = response.unwrap();
        assert_eq!(response[0], 0x06); // OpenConnectionReply1
    }

    #[test]
    fn test_connection_management() {
        use std::net::SocketAddr;
        
        let socket = RakNetSocket::new(12345);
        let addr: SocketAddr = "127.0.0.1:19132".parse().unwrap();
        let client_guid = 98765;
        
        // Add connection
        socket.add_connection(addr, client_guid, 1400);
        
        let conn = socket.get_connection(&addr);
        assert!(conn.is_some());
        assert_eq!(conn.unwrap().client_guid, client_guid);
        
        // Update state
        socket.update_connection_state(&addr, ConnectionState::Connected);
        let conn = socket.get_connection(&addr);
        assert_eq!(conn.unwrap().state, ConnectionState::Connected);
        
        // Mark game started
        socket.mark_game_started(&addr);
        let conn = socket.get_connection(&addr);
        assert!(conn.unwrap().game_started);
        
        // Remove connection
        socket.remove_connection(&addr);
        assert!(socket.get_connection(&addr).is_none());
    }

    #[test]
    fn test_network_event_creation() {
        use std::net::SocketAddr;
        
        let addr: SocketAddr = "127.0.0.1:19132".parse().unwrap();
        
        let event = NetworkEvent::Connected {
            addr,
            client_guid: 12345,
        };
        
        match event {
            NetworkEvent::Connected { addr: a, client_guid: g } => {
                assert_eq!(a, addr);
                assert_eq!(g, 12345);
            }
            _ => panic!("Wrong event type"),
        }
    }

    #[test]
    fn test_split_packet_reassembly() {
        use std::net::SocketAddr;

        let socket = RakNetSocket::new(98765);
        let addr: SocketAddr = "127.0.0.1:19132".parse().unwrap();
        socket.add_connection(addr, 55555, 1400);

        // Build a frame set with two split fragments (reliable + split)
        let mut data = BytesMut::new();
        data.put_u8(0x80); // Frame set ID
        put_u24_le(&mut data, 0); // Sequence

        // First fragment (index 0)
        data.put_u8(0x48); // Reliable (0x40) + Split (0x08)
        let fragment1 = [0x01u8, 0x02, 0x03];
        data.put_u16((fragment1.len() * 8) as u16);
        put_u24_le(&mut data, 0); // reliable index
        data.put_u32(2); // split count
        data.put_u16(0x1234); // split ID
        data.put_u32(0); // split index
        data.put_slice(&fragment1);

        // Second fragment (index 1)
        data.put_u8(0x48); // Reliable + Split
        let fragment2 = [0x04u8, 0x05, 0x06];
        data.put_u16((fragment2.len() * 8) as u16);
        put_u24_le(&mut data, 1); // reliable index
        data.put_u32(2); // split count
        data.put_u16(0x1234); // same split ID
        data.put_u32(1); // split index
        data.put_slice(&fragment2);

        let (_seq, frames) = socket.decode_frame_set(&data.freeze(), &addr);
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].as_ref(), &[0x01, 0x02, 0x03, 0x04, 0x05, 0x06]);
    }

    fn put_u24_le(buf: &mut BytesMut, value: u32) {
        buf.put_u8((value & 0xff) as u8);
        buf.put_u8(((value >> 8) & 0xff) as u8);
        buf.put_u8(((value >> 16) & 0xff) as u8);
    }

    #[test]
    fn test_invalid_unconnected_ping() {
        let socket = RakNetSocket::new(12345);
        
        // Too short
        let data = vec![0x01];
        assert!(socket.handle_unconnected_ping(&data).is_none());
        
        // Wrong magic
        let mut data = BytesMut::new();
        data.put_u8(0x01);
        data.put_u64(1234567890);
        data.put_slice(&[0xff; 16]); // Wrong magic
        assert!(socket.handle_unconnected_ping(&data).is_none());
    }
}
