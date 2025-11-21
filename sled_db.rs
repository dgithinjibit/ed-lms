/// SyncSenta Local - Sled Database Persistence Layer
/// 
/// This module provides local, embedded storage for chat history using sled.
/// Designed with encryption-ready structure for future security enhancements.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sled::Db;
use std::path::PathBuf;

/// Message role in conversation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageRole {
    User,
    Assistant,
}

/// A single chat message with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: u64,
    pub role: MessageRole,
    pub content: String,
    pub timestamp: DateTime<Utc>,
}

/// Storage manager for chat history
pub struct ChatStorage {
    db: Db,
    message_tree: sled::Tree,
    counter_tree: sled::Tree,
}

impl ChatStorage {
    /// Initialize the sled database
    /// 
    /// # Arguments
    /// * `db_path` - Path to the database directory (relative to executable)
    /// 
    /// # Returns
    /// * `Result<Self>` - Initialized storage or error
    pub fn new(db_path: Option<PathBuf>) -> Result<Self> {
        let path = if let Some(p) = db_path {
            p
        } else {
            // Default: store in data/ directory relative to executable
            let exe_path = std::env::current_exe()
                .context("Failed to get executable path")?;
            let exe_dir = exe_path
                .parent()
                .context("Failed to get executable directory")?;
            exe_dir.join("data").join("chat_history")
        };

        log::info!("Initializing database at: {:?}", path);

        // Create parent directory if it doesn't exist
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .context("Failed to create database directory")?;
        }

        // Open sled database
        let db = sled::open(&path)
            .context("Failed to open sled database")?;

        // Create separate trees for messages and counters
        let message_tree = db
            .open_tree("messages")
            .context("Failed to open messages tree")?;
        
        let counter_tree = db
            .open_tree("counters")
            .context("Failed to open counters tree")?;

        log::info!("Database initialized successfully");

        Ok(Self {
            db,
            message_tree,
            counter_tree,
        })
    }

    /// Get the next message ID (auto-increment)
    fn next_id(&self) -> Result<u64> {
        let counter_key = b"message_id_counter";
        
        let id = self
            .counter_tree
            .fetch_and_update(counter_key, |old| {
                let num = match old {
                    Some(bytes) => {
                        let arr: [u8; 8] = bytes.try_into().ok()?;
                        u64::from_be_bytes(arr)
                    }
                    None => 0,
                };
                Some((num + 1).to_be_bytes().to_vec())
            })
            .context("Failed to increment message ID counter")?;

        match id {
            Some(bytes) => {
                let arr: [u8; 8] = bytes.as_ref().try_into()
                    .context("Invalid counter bytes")?;
                Ok(u64::from_be_bytes(arr))
            }
            None => Ok(0),
        }
    }

    /// Save a message to the database
    /// 
    /// # Arguments
    /// * `role` - The role of the message sender (User or Assistant)
    /// * `content` - The message content
    /// 
    /// # Returns
    /// * `Result<ChatMessage>` - The saved message with ID and timestamp
    /// 
    /// # Encryption Note
    /// Future enhancement: Encrypt `content` before serialization using AES-GCM
    /// with a key derived from user password via Argon2. The encryption layer
    /// should be added here before `serde_json::to_vec`.
    pub fn save_message(&self, role: MessageRole, content: String) -> Result<ChatMessage> {
        let id = self.next_id()?;
        let timestamp = Utc::now();

        let message = ChatMessage {
            id,
            role,
            content: content.clone(),
            timestamp,
        };

        // Serialize message
        // TODO: Add encryption layer here
        // let encrypted_content = encrypt(&content, &encryption_key)?;
        let serialized = serde_json::to_vec(&message)
            .context("Failed to serialize message")?;

        // Store with ID as key
        let key = id.to_be_bytes();
        self.message_tree
            .insert(&key, serialized)
            .context("Failed to insert message")?;

        // Flush to disk for durability
        self.message_tree
            .flush()
            .context("Failed to flush message tree")?;

        log::debug!("Saved message ID: {}", id);

        Ok(message)
    }

    /// Load all messages from the database
    /// 
    /// # Returns
    /// * `Result<Vec<ChatMessage>>` - All messages ordered by ID (chronological)
    /// 
    /// # Encryption Note
    /// Future enhancement: Decrypt `content` after deserialization using the
    /// same key derivation process. Add decryption layer after `serde_json::from_slice`.
    pub fn load_messages(&self) -> Result<Vec<ChatMessage>> {
        let mut messages = Vec::new();

        for item in self.message_tree.iter() {
            let (_key, value) = item.context("Failed to read message from database")?;

            // Deserialize message
            // TODO: Add decryption layer here
            // let decrypted_content = decrypt(&value, &encryption_key)?;
            let message: ChatMessage = serde_json::from_slice(&value)
                .context("Failed to deserialize message")?;

            messages.push(message);
        }

        // Sort by ID to ensure chronological order
        messages.sort_by_key(|m| m.id);

        log::debug!("Loaded {} messages from database", messages.len());

        Ok(messages)
    }

    /// Get conversation history in format suitable for inference engine
    /// 
    /// # Returns
    /// * `Vec<(String, String)>` - Pairs of (user_message, assistant_response)
    pub fn get_conversation_history(&self) -> Result<Vec<(String, String)>> {
        let messages = self.load_messages()?;
        let mut history = Vec::new();
        let mut current_user_msg: Option<String> = None;

        for msg in messages {
            match msg.role {
                MessageRole::User => {
                    current_user_msg = Some(msg.content);
                }
                MessageRole::Assistant => {
                    if let Some(user_msg) = current_user_msg.take() {
                        history.push((user_msg, msg.content));
                    }
                }
            }
        }

        Ok(history)
    }

    /// Clear all messages (for testing or reset functionality)
    pub fn clear_all(&self) -> Result<()> {
        self.message_tree.clear()
            .context("Failed to clear messages")?;
        self.counter_tree.clear()
            .context("Failed to clear counters")?;
        self.db.flush()
            .context("Failed to flush database")?;
        
        log::info!("All messages cleared from database");
        
        Ok(())
    }

    /// Get total message count
    pub fn message_count(&self) -> Result<usize> {
        Ok(self.message_tree.len())
    }
}

/// Encryption utilities (placeholder for future implementation)
/// 
/// To implement encryption:
/// 1. Add dependencies to Cargo.toml:
///    - aes-gcm = "0.10"
///    - argon2 = "0.5"
/// 2. Implement key derivation from user password using Argon2
/// 3. Implement encrypt/decrypt functions using AES-GCM
/// 4. Store salt and nonce alongside encrypted data
/// 5. Integrate into save_message and load_messages
#[allow(dead_code)]
mod encryption {
    // Future encryption implementation
    // 
    // pub fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32]> {
    //     use argon2::Argon2;
    //     // Implement Argon2 key derivation
    // }
    // 
    // pub fn encrypt(data: &str, key: &[u8; 32]) -> Result<Vec<u8>> {
    //     use aes_gcm::{Aes256Gcm, KeyInit};
    //     // Implement AES-GCM encryption
    // }
    // 
    // pub fn decrypt(data: &[u8], key: &[u8; 32]) -> Result<String> {
    //     use aes_gcm::{Aes256Gcm, KeyInit};
    //     // Implement AES-GCM decryption
    // }
}
