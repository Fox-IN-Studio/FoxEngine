use crate::{NetworkEvent, Result, raknet::*};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use bytes::{Bytes, BufMut};
use std::net::SocketAddr;
use std::sync::Arc;

/// Network server
pub struct NetworkServer {
    socket: Arc<UdpSocket>,
    raknet: Arc<RakNetSocket>,
    event_tx: mpsc::UnboundedSender<NetworkEvent>,
    event_rx: mpsc::UnboundedReceiver<NetworkEvent>,
}

impl NetworkServer {
    /// Create a new network server
    pub async fn bind(addr: impl Into<SocketAddr>) -> Result<Self> {
        let socket = UdpSocket::bind(addr.into()).await?;
        let local_addr = socket.local_addr()?;
        
        tracing::info!("Network server listening on {}", local_addr);

        let server_guid = rand::random::<u64>();
        let raknet = Arc::new(RakNetSocket::new(server_guid));

        let (event_tx, event_rx) = mpsc::unbounded_channel();

        Ok(Self {
            socket: Arc::new(socket),
            raknet,
            event_tx,
            event_rx,
        })
    }

    /// Start the network server
    pub async fn run(self) -> Result<ServerHandle> {
        let socket = self.socket.clone();
        let raknet = self.raknet.clone();
        let event_tx = self.event_tx.clone();

        // Spawn receive task
        tokio::spawn(async move {
            let mut buf = vec![0u8; 2048];
            
            loop {
                match socket.recv_from(&mut buf).await {
                    Ok((len, addr)) => {
                        let data = &buf[..len];
                        if let Err(e) = Self::handle_packet(&socket, &raknet, &event_tx, data, addr).await {
                            tracing::warn!("Failed to handle packet from {}: {}", addr, e);
                        }
                    }
                    Err(e) => {
                        tracing::error!("Failed to receive packet: {}", e);
                        break;
                    }
                }
            }
        });

        Ok(ServerHandle {
            raknet: self.raknet,
            socket: self.socket,
            event_rx: self.event_rx,
        })
    }

    async fn handle_packet(
        socket: &UdpSocket,
        raknet: &RakNetSocket,
        event_tx: &mpsc::UnboundedSender<NetworkEvent>,
        data: &[u8],
        addr: SocketAddr,
    ) -> Result<()> {
        if data.is_empty() {
            return Ok(());
        }

        let packet_id = RakNetPacketId::from_u8(data[0]);
        tracing::trace!("Received packet: ID=0x{:02x} from {}, size={} bytes", data[0], addr, data.len());

        // Check for RequestNetworkSettings (0xc1) - modern Bedrock 1.20+
        if data[0] == 0xc1 {
            tracing::info!("⚡ Received RequestNetworkSettings (0xc1) from {} BEFORE RakNet handshake!", addr);
            // TODO: Send NetworkSettings immediately as unconnected packet
            return Ok(());
        }

        match packet_id {
            Some(RakNetPacketId::UnconnectedPing) => {
                // Only respond to UnconnectedPing if not already connected
                // (avoid confusion with other 0x01 packets on different ports)
                if raknet.get_connection(&addr).is_none() {
                    if let Some(response) = raknet.handle_unconnected_ping(data) {
                        socket.send_to(&response, addr).await?;
                    }
                } else {
                    tracing::trace!("Ignoring UnconnectedPing from already connected client {}", addr);
                }
            }
            Some(RakNetPacketId::OpenConnectionRequest1) => {
                if let Some(response) = raknet.handle_open_connection_request1(data) {
                    socket.send_to(&response, addr).await?;
                }
            }
            Some(RakNetPacketId::OpenConnectionRequest2) => {
                if let Some(response) = raknet.handle_open_connection_request2(data, addr) {
                    socket.send_to(&response, addr).await?;
                }
            }
            Some(RakNetPacketId::FrameSetPacket) => {
                let (sequence, frames) = raknet.decode_frame_set(data, &addr);
                
                // Send ACK for received frame set
                let ack = raknet.create_ack(sequence);
                socket.send_to(&ack, addr).await?;
                
                for frame in frames {
                    if frame.is_empty() {
                        continue;
                    }

                    // A frame can contain multiple packets concatenated
                    // We need to parse each packet from the frame
                    let mut offset = 0;
                    while offset < frame.len() {
                        let packet_id = frame[offset];
                        let frame_id = RakNetPacketId::from_u8(packet_id);
                        tracing::trace!("Received frame packet ID: 0x{:02x} from {} at offset {}", packet_id, addr, offset);
                        
                        // Determine packet length based on packet type
                        let packet_len = match frame_id {
                            Some(RakNetPacketId::ConnectedPing) => {
                                // ConnectedPing: ID (1) + timestamp (8) = 9 bytes
                                9
                            }
                            Some(RakNetPacketId::ConnectedPong) => {
                                // ConnectedPong: ID (1) + ping_time (8) + pong_time (8) = 17 bytes
                                17
                            }
                            Some(RakNetPacketId::ConnectionRequest) => {
                                // ConnectionRequest is the entire remaining frame for this packet type
                                frame.len() - offset
                            }
                            Some(RakNetPacketId::NewIncomingConnection) => {
                                // NewIncomingConnection is usually the entire remaining frame
                                frame.len() - offset
                            }
                            _ => {
                                // For game packets or unknown packets, we need to read the entire remaining frame
                                // because we don't know the exact length
                                frame.len() - offset
                            }
                        };
                        
                        // Extract this packet
                        let packet_end = (offset + packet_len).min(frame.len());
                        let packet = &frame[offset..packet_end];
                    
                    match frame_id {
                        Some(RakNetPacketId::ConnectionRequest) => {
                            // Check if already connected to prevent duplicate responses
                            if let Some(conn) = raknet.get_connection(&addr) {
                                if conn.state == ConnectionState::Connected {
                                    tracing::trace!("Ignoring duplicate ConnectionRequest from already connected client {}", addr);
                                    break; // Exit packet parsing loop for this frame
                                }
                            }
                            
                            if let Some(response) = raknet.handle_connection_request(packet, &addr) {
                                tracing::debug!("Sending ConnectionRequestAccepted to {}", addr);
                                if let Some(packet) = raknet.encode_frame_set(&addr, response, true) {
                                    socket.send_to(&packet, addr).await?;
                                    tracing::debug!("ConnectionRequestAccepted sent successfully to {}", addr);
                                } else {
                                    tracing::error!("Failed to encode frame set for ConnectionRequestAccepted to {}", addr);
                                }
                            } else {
                                tracing::error!("Failed to handle connection request from {}", addr);
                            }
                            break; // ConnectionRequest consumes entire remaining frame
                        }
                        Some(RakNetPacketId::NewIncomingConnection) => {
                            tracing::info!("Client fully connected: {}", addr);
                            
                            if let Some(conn) = raknet.get_connection(&addr) {
                                let _ = event_tx.send(NetworkEvent::Connected {
                                    addr,
                                    client_guid: conn.client_guid,
                                });
                            }
                            break; // NewIncomingConnection consumes entire remaining frame
                        }
                        Some(RakNetPacketId::DisconnectNotification) => {
                            tracing::info!("Client disconnected: {}", addr);
                            raknet.remove_connection(&addr);
                            let _ = event_tx.send(NetworkEvent::Disconnected { addr });
                            break; // DisconnectNotification is final packet
                        }
                        Some(RakNetPacketId::ConnectedPing) => {
                            tracing::trace!("ConnectedPing from {}", addr);

                            // Check if this is the first game packet to trigger Connected event
                            let should_trigger_connected = if let Some(conn) = raknet.get_connection(&addr) {
                                tracing::trace!(
                                    "ConnectedPing connection state={:?}, game_started={} for {}",
                                    conn.state,
                                    conn.game_started,
                                    addr
                                );
                                if conn.state == ConnectionState::Connected && !conn.game_started {
                                    tracing::info!("Client connected and ready: {}", addr);
                                    raknet.mark_game_started(&addr);
                                    true
                                } else {
                                    false
                                }
                            } else {
                                false
                            };
                            
                            if should_trigger_connected {
                                if let Some(conn) = raknet.get_connection(&addr) {
                                    let _ = event_tx.send(NetworkEvent::Connected {
                                        addr,
                                        client_guid: conn.client_guid,
                                    });
                                }
                            }
                            
                            // Send ConnectedPong back
                            if packet.len() >= 9 {
                                let time = u64::from_be_bytes([
                                    packet[1], packet[2], packet[3], packet[4],
                                    packet[5], packet[6], packet[7], packet[8],
                                ]);
                                let mut pong = bytes::BytesMut::with_capacity(17);
                                pong.put_u8(0x03); // ConnectedPong
                                pong.put_u64(time);
                                pong.put_u64(0); // Server time
                                
                                if let Some(pong_packet) = raknet.encode_frame_set(&addr, pong.freeze(), false) {
                                    let _ = socket.send_to(&pong_packet, addr).await;
                                }
                            }
                            
                            // ConnectedPing may be followed by address data (IPv6) in NewIncomingConnection frames
                            // Don't parse remaining data as separate packets - it's not game data
                            break;
                        }
                        _ => {
                            // Check if this is the first game packet to trigger Connected event
                            let should_trigger_connected = if let Some(conn) = raknet.get_connection(&addr) {
                                tracing::trace!(
                                    "Game packet connection state={:?}, game_started={} for {}",
                                    conn.state,
                                    conn.game_started,
                                    addr
                                );
                                if conn.state == ConnectionState::Connected && !conn.game_started {
                                    tracing::info!("Client connected and ready: {}", addr);
                                    raknet.mark_game_started(&addr);
                                    true
                                } else {
                                    false
                                }
                            } else {
                                false
                            };
                            
                            if should_trigger_connected {
                                if let Some(conn) = raknet.get_connection(&addr) {
                                    let _ = event_tx.send(NetworkEvent::Connected {
                                        addr,
                                        client_guid: conn.client_guid,
                                    });
                                }
                            }
                            
                            // Log packet content for debugging
                            if !packet.is_empty() {
                                tracing::trace!("Unknown/Game packet ID: 0x{:02x} from {}, size: {} bytes, full hex: {:02x?}", 
                                    packet[0], addr, packet.len(), &packet[..packet.len().min(64)]);
                            }
                            
                            // Forward game packet
                            let _ = event_tx.send(NetworkEvent::Packet {
                                addr,
                                data: Bytes::copy_from_slice(packet),
                            });
                        }
                    }
                    
                    // Advance offset to next packet in frame
                    offset += packet_len;
                    
                    // If we've processed a ConnectionRequest or similar full-frame packet, break
                    if packet_len >= frame.len() - offset + packet_len {
                        break;
                    }
                }
                }
            }
            Some(RakNetPacketId::Ack) => {
                // Client acknowledged our packet - good, but we don't need to do anything
                tracing::trace!("Received ACK from {}", addr);
            }
            _ => {
                tracing::trace!("Unknown/unhandled RakNet packet: 0x{:02x} from {}", data[0], addr);
            }
        }

        Ok(())
    }
}

/// Handle to control the server
pub struct ServerHandle {
    raknet: Arc<RakNetSocket>,
    socket: Arc<UdpSocket>,
    event_rx: mpsc::UnboundedReceiver<NetworkEvent>,
}

impl ServerHandle {
    /// Send a packet to a client
    pub async fn send_packet(&self, addr: SocketAddr, data: Bytes) -> Result<()> {
        tracing::trace!("Sending game packet to {}, size={} bytes, ID=0x{:02x}", addr, data.len(), if data.is_empty() { 0 } else { data[0] });
        if let Some(packet) = self.raknet.encode_frame_set(&addr, data, true) {
            self.socket.send_to(&packet, addr).await?;
            tracing::trace!("Game packet sent successfully to {}", addr);
        } else {
            tracing::error!("Failed to encode frame set for game packet to {}", addr);
        }
        Ok(())
    }

    /// Receive next network event
    pub async fn recv_event(&mut self) -> Option<NetworkEvent> {
        self.event_rx.recv().await
    }
}
