// IPC - Inter-Process Communication for multi-process browser architecture

pub mod messages;
pub mod channel;
pub mod shared_memory;

pub use messages::IPCMessage;
pub use channel::IPCChannel;

use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum IPCError {
    #[error("IO error: {0}")]
    IOError(#[from] io::Error),
    
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    
    #[error("Channel closed")]
    ChannelClosed,
    
    #[error("Connection timeout")]
    Timeout,
    
    #[error("Invalid message")]
    InvalidMessage,
}

pub type Result<T> = std::result::Result<T, IPCError>;
