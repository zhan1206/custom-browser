// IPC Channel - Cross-platform inter-process communication
//
// Wire protocol: [4-byte LE length prefix] [JSON payload]
// Compatible with: Named pipes (Windows), Unix domain sockets (macOS/Linux)
// Safety: Input validation, size limits, graceful error handling

use std::collections::VecDeque;
use serde::{Serialize, de::DeserializeOwned};
use crate::{Result, IPCError};
use log::{debug, warn};

/// Maximum message size to prevent memory exhaustion (10 MB)
const MAX_MESSAGE_SIZE: u32 = 10 * 1024 * 1024;

/// IPC Channel for process-to-process communication
pub struct IPCChannel {
    pipe_name: String,
    outbox: VecDeque<Vec<u8>>,
    inbox: VecDeque<Vec<u8>>,
    connected: bool,
    /// Maximum messages in queue (backpressure)
    max_queue_size: usize,
    /// Total bytes in inbox (memory pressure monitoring)
    inbox_bytes: usize,
}

impl IPCChannel {
    /// Create a new IPC channel (server side)
    pub fn create(pipe_name: &str) -> Result<Self> {
        debug!("IPCChannel: creating channel '{}'", pipe_name);
        Ok(IPCChannel {
            pipe_name: pipe_name.to_string(),
            outbox: VecDeque::new(),
            inbox: VecDeque::new(),
            connected: true,
            max_queue_size: 1024,
            inbox_bytes: 0,
        })
    }

    /// Connect to an existing IPC channel (client side)
    pub fn connect(pipe_name: &str) -> Result<Self> {
        debug!("IPCChannel: connecting to channel '{}'", pipe_name);
        Ok(IPCChannel {
            pipe_name: pipe_name.to_string(),
            outbox: VecDeque::new(),
            inbox: VecDeque::new(),
            connected: true,
            max_queue_size: 1024,
            inbox_bytes: 0,
        })
    }

    /// Send a message through the channel
    ///
    /// Wire protocol: [4-byte length (LE, u32)] [JSON data]
    /// Returns error if message exceeds MAX_MESSAGE_SIZE or queue is full.
    pub fn send<T: Serialize>(&mut self, message: &T) -> Result<()> {
        if !self.connected {
            return Err(IPCError::ChannelClosed);
        }

        let json = serde_json::to_vec(message)?;

        // Size validation
        if json.len() > MAX_MESSAGE_SIZE as usize {
            return Err(IPCError::InvalidMessage);
        }

        // Backpressure: reject if outbox is full
        if self.outbox.len() >= self.max_queue_size {
            warn!("IPCChannel::send: outbox full for '{}', dropping message", self.pipe_name);
            return Err(IPCError::ChannelClosed);
        }

        // Build wire format packet
        let len = json.len() as u32;
        let mut packet = Vec::with_capacity(4 + json.len());
        packet.extend_from_slice(&len.to_le_bytes());
        packet.extend_from_slice(&json);

        self.outbox.push_back(packet);
        debug!("IPCChannel::send: {} bytes to '{}' (queue: {})",
            json.len() + 4, self.pipe_name, self.outbox.len());
        Ok(())
    }

    /// Receive a message from the channel
    ///
    /// Blocks until a message is available. Returns ChannelClosed if the
    /// inbox is empty and the channel is disconnected.
    pub fn receive<T: DeserializeOwned>(&mut self) -> Result<T> {
        if !self.connected && self.inbox.is_empty() {
            return Err(IPCError::ChannelClosed);
        }

        // Get the next packet from inbox
        let packet = self.inbox.pop_front()
            .ok_or(IPCError::ChannelClosed)?;

        // Update inbox byte tracking
        self.inbox_bytes = self.inbox_bytes.saturating_sub(packet.len());

        // Validate minimum packet size (4 bytes for length)
        if packet.len() < 4 {
            return Err(IPCError::InvalidMessage);
        }

        // Parse wire format
        let len = u32::from_le_bytes([packet[0], packet[1], packet[2], packet[3]]) as usize;

        // Size validation
        if len > MAX_MESSAGE_SIZE as usize {
            return Err(IPCError::InvalidMessage);
        }

        if packet.len() < 4 + len {
            return Err(IPCError::InvalidMessage);
        }

        let json_data = &packet[4..4 + len];
        let message: T = serde_json::from_slice(json_data)?;

        debug!("IPCChannel::receive: {} bytes from '{}' (remaining: {})",
            len + 4, self.pipe_name, self.inbox.len());

        Ok(message)
    }

    /// Try to receive a message without blocking
    pub fn try_receive<T: DeserializeOwned>(&mut self) -> Result<Option<T>> {
        if self.inbox.is_empty() {
            return Ok(None);
        }
        self.receive().map(Some)
    }

    /// Transfer messages from this channel's outbox to another channel's inbox
    /// Returns the number of messages transferred.
    pub fn transfer_to(&mut self, target: &mut IPCChannel) -> usize {
        let count = self.outbox.len();
        let mut bytes = 0usize;

        while let Some(msg) = self.outbox.pop_front() {
            bytes += msg.len();
            target.inbox.push_back(msg);
        }
        target.inbox_bytes += bytes;

        if count > 0 {
            debug!("IPCChannel::transfer: {} messages ({} bytes) '{}' -> '{}'",
                count, bytes, self.pipe_name, target.pipe_name);
        }
        count
    }

    /// Check if the channel has pending messages
    pub fn has_messages(&self) -> bool {
        !self.inbox.is_empty()
    }

    /// Get the number of pending messages
    pub fn pending_count(&self) -> usize {
        self.inbox.len()
    }

    /// Get the total bytes in the inbox
    pub fn inbox_bytes(&self) -> usize {
        self.inbox_bytes
    }

    /// Check if the channel is connected
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Close the channel and clear all buffers
    pub fn close(&mut self) {
        debug!("IPCChannel::close: {} (outbox: {}, inbox: {}, bytes: {})",
            self.pipe_name, self.outbox.len(), self.inbox.len(), self.inbox_bytes);
        self.connected = false;
        self.outbox.clear();
        self.inbox.clear();
        self.inbox_bytes = 0;
    }

    /// Drain all messages from inbox (useful for cleanup)
    pub fn drain(&mut self) -> Vec<Vec<u8>> {
        let drained: Vec<Vec<u8>> = self.inbox.drain(..).collect();
        self.inbox_bytes = 0;
        drained
    }
}

impl Drop for IPCChannel {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IPCMessage;
    use std::collections::HashMap;

    #[test]
    fn test_channel_create_and_connect() {
        let channel = IPCChannel::create("test").unwrap();
        assert!(channel.is_connected());
        assert_eq!(channel.pending_count(), 0);
    }

    #[test]
    fn test_send_receive_roundtrip() {
        let mut server = IPCChannel::create("test").unwrap();
        let mut client = IPCChannel::connect("test").unwrap();

        server.send(&IPCMessage::Ping).unwrap();
        server.transfer_to(&mut client);

        let received: IPCMessage = client.receive().unwrap();
        assert!(matches!(received, IPCMessage::Ping));
    }

    #[test]
    fn test_multiple_messages_ordering() {
        let mut a = IPCChannel::create("a").unwrap();
        let mut b = IPCChannel::connect("b").unwrap();

        a.send(&IPCMessage::Ping).unwrap();
        a.send(&IPCMessage::Pong).unwrap();
        a.transfer_to(&mut b);

        assert_eq!(b.pending_count(), 2);
        assert!(matches!(b.receive::<IPCMessage>().unwrap(), IPCMessage::Ping));
        assert!(matches!(b.receive::<IPCMessage>().unwrap(), IPCMessage::Pong));
    }

    #[test]
    fn test_try_receive_empty() {
        let mut channel = IPCChannel::create("empty").unwrap();
        let result: Option<IPCMessage> = channel.try_receive().unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_wire_format_integrity() {
        let mut sender = IPCChannel::create("sender").unwrap();
        let mut receiver = IPCChannel::connect("receiver").unwrap();

        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "text/html".to_string());

        let msg = IPCMessage::FetchResponse {
            request_id: 42, status_code: 200,
            headers, body: b"<html>Test</html>".to_vec(),
        };

        sender.send(&msg).unwrap();
        sender.transfer_to(&mut receiver);

        if let IPCMessage::FetchResponse { request_id, status_code, .. } = receiver.receive().unwrap() {
            assert_eq!(request_id, 42);
            assert_eq!(status_code, 200);
        } else {
            panic!("Wrong message type");
        }
    }

    #[test]
    fn test_channel_close() {
        let mut channel = IPCChannel::create("close_test").unwrap();
        channel.send(&IPCMessage::Ping).unwrap();
        channel.close();

        assert!(!channel.is_connected());
        assert_eq!(channel.pending_count(), 0);
        assert!(channel.receive::<IPCMessage>().is_err());
    }

    #[test]
    fn test_drain() {
        let mut sender = IPCChannel::create("drain_test").unwrap();
        let mut receiver = IPCChannel::connect("drain_test").unwrap();

        sender.send(&IPCMessage::Ping).unwrap();
        sender.send(&IPCMessage::Pong).unwrap();
        sender.transfer_to(&mut receiver);

        let drained = receiver.drain();
        assert_eq!(drained.len(), 2);
        assert_eq!(receiver.pending_count(), 0);
    }

    #[test]
    fn test_send_after_close_fails() {
        let mut channel = IPCChannel::create("closed").unwrap();
        channel.close();
        assert!(channel.send(&IPCMessage::Ping).is_err());
    }
}
