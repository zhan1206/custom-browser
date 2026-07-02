// Data Storage - Bookmarks, History, Cookies, Cache persistence
// Includes encryption support for sensitive data

pub mod bookmarks;
pub mod history;
pub mod cache;

use std::path::PathBuf;
use log::info;

/// Encryption key for local storage (generated per-install)
/// In production, this would use OS keychain or hardware-backed storage
pub struct EncryptionKey {
    key: [u8; 32], // AES-256 key
    initialized: bool,
}

impl EncryptionKey {
    pub fn new() -> Self {
        EncryptionKey {
            key: [0u8; 32],
            initialized: false,
        }
    }

    /// Generate or load the encryption key
    pub fn init(&mut self, data_dir: &PathBuf) -> Result<(), String> {
        let key_path = data_dir.join(".encryption_key");
        
        if key_path.exists() {
            // Load existing key
            let key_data = std::fs::read(&key_path)
                .map_err(|e| format!("Failed to read encryption key: {}", e))?;
            if key_data.len() >= 32 {
                self.key.copy_from_slice(&key_data[..32]);
                self.initialized = true;
                return Ok(());
            }
        }
        
        // Generate cryptographically secure random key
        use rand::RngCore;
        let mut rng = rand::rngs::OsRng;
        rng.fill_bytes(&mut self.key);
        
        // Save key
        std::fs::create_dir_all(data_dir)
            .map_err(|e| format!("Failed to create data dir: {}", e))?;
        std::fs::write(&key_path, &self.key)
            .map_err(|e| format!("Failed to save encryption key: {}", e))?;
        
        // Set restrictive permissions (Unix only)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&key_path, 
                std::fs::Permissions::from_mode(0o600));
        }
        
        self.initialized = true;
        info!("Encryption key generated and saved");
        Ok(())
    }

    /// Encrypt data using AES-256-GCM (authenticated encryption)
    pub fn encrypt(&self, data: &[u8]) -> Vec<u8> {
        if !self.initialized { return data.to_vec(); }

        use aes_gcm::{Aes256Gcm, KeyInit, aead::Aead};
        use rand::RngCore;

        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .expect("AES-256-GCM key must be 32 bytes");
        let mut nonce_bytes = [0u8; 12];
        rand::rngs::OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = aes_gcm::Nonce::from_slice(&nonce_bytes);

        match cipher.encrypt(nonce, data) {
            Ok(ciphertext) => {
                // Prepend nonce to ciphertext: [12 bytes nonce][ciphertext + auth tag]
                let mut result = Vec::with_capacity(12 + ciphertext.len());
                result.extend_from_slice(&nonce_bytes);
                result.extend_from_slice(&ciphertext);
                result
            }
            Err(_) => data.to_vec(), // Fallback: return plaintext on error
        }
    }

    /// Decrypt data using AES-256-GCM
    pub fn decrypt(&self, data: &[u8]) -> Vec<u8> {
        if !self.initialized || data.len() < 12 { return data.to_vec(); }

        use aes_gcm::{Aes256Gcm, KeyInit, aead::Aead};

        let (nonce_bytes, ciphertext) = data.split_at(12);
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .expect("AES-256-GCM key must be 32 bytes");
        let nonce = aes_gcm::Nonce::from_slice(nonce_bytes);

        match cipher.decrypt(nonce, ciphertext) {
            Ok(plaintext) => plaintext,
            Err(_) => data.to_vec(), // Fallback: return as-is on decryption failure
        }
    }
}

/// Storage manager for browser persistent data
pub struct StorageManager {
    data_dir: PathBuf,
    encryption: EncryptionKey,
    initialized: bool,
}

impl StorageManager {
    pub fn new() -> Self {
        let data_dir = dirs_data_dir().unwrap_or_else(|| PathBuf::from("./browser_data"));
        Self::with_data_dir(data_dir)
    }

    /// Create a StorageManager with a specific data directory
    pub fn with_data_dir(data_dir: PathBuf) -> Self {
        StorageManager {
            data_dir,
            encryption: EncryptionKey::new(),
            initialized: false,
        }
    }

    /// Initialize storage (create directories, open databases, init encryption)
    pub fn init(&mut self) -> Result<(), String> {
        std::fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed to create data directory: {}", e))?;
        
        // Initialize encryption
        self.encryption.init(&self.data_dir)?;
        
        info!("Storage initialized at: {:?} (encryption: {})", 
            self.data_dir, 
            if self.encryption.initialized { "enabled" } else { "disabled" });
        
        self.initialized = true;
        Ok(())
    }

    /// Get the data directory path
    pub fn data_dir(&self) -> &PathBuf {
        &self.data_dir
    }

    /// Get the bookmarks database path
    pub fn bookmarks_db_path(&self) -> PathBuf {
        self.data_dir.join("bookmarks.db")
    }

    /// Get the history database path
    pub fn history_db_path(&self) -> PathBuf {
        self.data_dir.join("history.db")
    }

    /// Get the cookies database path
    pub fn cookies_db_path(&self) -> PathBuf {
        self.data_dir.join("cookies.db")
    }

    /// Get the cache directory path
    pub fn cache_dir(&self) -> PathBuf {
        self.data_dir.join("cache")
    }

    /// Encrypt data before storing
    pub fn encrypt_data(&self, data: &[u8]) -> Vec<u8> {
        self.encryption.encrypt(data)
    }

    /// Decrypt data after loading
    pub fn decrypt_data(&self, data: &[u8]) -> Vec<u8> {
        self.encryption.decrypt(data)
    }

    /// Clear all stored data
    pub fn clear_all(&mut self) -> Result<(), String> {
        std::fs::remove_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed to clear data: {}", e))?;
        
        // Re-create directory
        std::fs::create_dir_all(&self.data_dir)
            .map_err(|e| format!("Failed to re-create data dir: {}", e))?;
        
        // Re-init encryption
        self.encryption.init(&self.data_dir)?;
        
        info!("All browsing data cleared");
        Ok(())
    }
}

impl Default for StorageManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Get the platform-specific user data directory
fn dirs_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var("APPDATA")
            .ok()
            .map(|p| PathBuf::from(p).join("CustomBrowser"))
    }
    
    #[cfg(target_os = "macos")]
    {
        std::env::var("HOME")
            .ok()
            .map(|p| PathBuf::from(p).join("Library/Application Support/CustomBrowser"))
    }
    
    #[cfg(target_os = "linux")]
    {
        std::env::var("XDG_DATA_HOME")
            .ok()
            .or_else(|| std::env::var("HOME").ok().map(|p| format!("{}/.local/share", p)))
            .map(|p| PathBuf::from(p).join("custom-browser"))
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        Some(PathBuf::from("./browser_data"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_creation() {
        let storage = StorageManager::new();
        assert!(!storage.initialized);
    }

    #[test]
    fn test_encryption_roundtrip() {
        let mut key = EncryptionKey::new();
        let tmp_dir = std::env::temp_dir().join("browser_test_encrypt");
        let _ = std::fs::create_dir_all(&tmp_dir);
        
        key.init(&tmp_dir).ok();
        
        let original = b"Hello, World! This is test data.";
        let encrypted = key.encrypt(original);
        let decrypted = key.decrypt(&encrypted);
        
        assert_eq!(&decrypted, original);
        assert_ne!(&encrypted, original); // Should be different
        
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
