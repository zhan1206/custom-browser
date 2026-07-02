// Connection Pool - TCP connection reuse

use std::collections::HashMap;
use std::net::TcpStream;
use std::time::{Instant, Duration};

/// A pooled TCP connection
struct PooledConnection {
    stream: TcpStream,
    host: String,
    port: u16,
    last_used: Instant,
    idle_timeout: Duration,
}

/// Connection pool for TCP connection reuse
pub struct ConnectionPool {
    connections: HashMap<String, Vec<PooledConnection>>,
    max_connections_per_host: usize,
    max_total_connections: usize,
    idle_timeout: Duration,
}

impl ConnectionPool {
    pub fn new() -> Self {
        ConnectionPool {
            connections: HashMap::new(),
            max_connections_per_host: 6,
            max_total_connections: 50,
            idle_timeout: Duration::from_secs(30),
        }
    }

    /// Get a connection from the pool or create a new one
    pub fn get_connection(&mut self, host: &str, port: u16) -> Result<TcpStream, std::io::Error> {
        let key = format!("{}:{}", host, port);
        
        // Try to reuse an existing connection
        if let Some(pool) = self.connections.get_mut(&key) {
            while let Some(mut conn) = pool.pop() {
                // Check if connection is still alive
                if conn.last_used.elapsed() < conn.idle_timeout {
                    // Test if connection is still valid
                    conn.stream.set_nonblocking(true)?;
                    let mut buf = [0u8; 1];
                    match conn.stream.peek(&mut buf) {
                        Ok(0) => continue, // Connection closed
                        Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            // Connection is alive
                            conn.stream.set_nonblocking(false)?;
                            return Ok(conn.stream);
                        }
                        _ => continue, // Other error, try next
                    }
                }
            }
        }
        
        // Create a new connection
        let addr = format!("{}:{}", host, port);
        TcpStream::connect(&addr)
    }

    /// Return a connection to the pool
    pub fn return_connection(&mut self, host: &str, port: u16, stream: TcpStream) {
        let key = format!("{}:{}", host, port);
        let pool = self.connections.entry(key).or_insert_with(Vec::new);
        
        if pool.len() < self.max_connections_per_host {
            pool.push(PooledConnection {
                stream,
                host: host.to_string(),
                port,
                last_used: Instant::now(),
                idle_timeout: self.idle_timeout,
            });
        }
        // If pool is full, drop the connection (it will be closed)
    }

    /// Clean up idle connections
    pub fn cleanup(&mut self) {
        let now = Instant::now();
        for pool in self.connections.values_mut() {
            pool.retain(|conn| conn.last_used.elapsed() < conn.idle_timeout);
        }
        self.connections.retain(|_, pool| !pool.is_empty());
    }

    /// Close all connections
    pub fn close_all(&mut self) {
        self.connections.clear();
    }
}

impl Default for ConnectionPool {
    fn default() -> Self {
        Self::new()
    }
}
