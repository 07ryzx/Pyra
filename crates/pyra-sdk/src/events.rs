use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Decision returned by HTTP or Gateway interceptors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterceptAction {
    Continue,
    Cancel,
}

/// Outgoing or incoming HTTP request inside Phoenix's network layer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: HashMap<String, String>,
    pub body: Option<serde_json::Value>,
}

/// Discord Gateway dispatch event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayEvent {
    pub event_type: String,
    pub sequence: Option<u64>,
    pub data: serde_json::Value,
}

/// Normalized chat message representation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageData {
    pub id: String,
    pub channel_id: String,
    pub guild_id: Option<String>,
    pub author_id: String,
    pub author_name: String,
    pub content: String,
    pub flags: u64,
    pub attachments: Vec<String>,
    pub edited: bool,
    pub deleted: bool,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Outgoing presence / Rich Presence activity payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresenceActivity {
    pub name: String,
    pub activity_type: u8,
    pub details: Option<String>,
    pub state: Option<String>,
    pub application_id: Option<String>,
    pub large_image: Option<String>,
    pub large_text: Option<String>,
    pub small_image: Option<String>,
    pub small_text: Option<String>,
    pub start_timestamp: Option<i64>,
    pub end_timestamp: Option<i64>,
    pub buttons: Vec<(String, String)>,
}

/// Slash/chat command registered by a plugin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandDefinition {
    pub name: String,
    pub description: String,
    pub usage: String,
}

/// Result of executing a plugin command.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandOutput {
    pub message: String,
    pub ephemeral: bool,
    pub data: Option<serde_json::Value>,
}
