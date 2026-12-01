use chrono::{DateTime, Utc};

use super::entry::EntryId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboundEntry {
    pub id: EntryId,
    pub date: String,
    pub mood: String,
    pub character: Option<String>,
    pub tags: Vec<String>,
    pub sticker_placements: String,
    pub photo_refs: String,
    pub weather: Option<String>,
    pub location: Option<String>,
    pub device_updated_at_ms: i64,
    pub deleted_at_ms: Option<i64>,
    pub title_ciphertext: Vec<u8>,
    pub title_nonce: Vec<u8>,
    pub body_ciphertext: Vec<u8>,
    pub body_nonce: Vec<u8>,
    pub letterings: Option<SealedEnvelope>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedEnvelope {
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncOutcome {
    pub pushed: u32,
    pub pulled: u32,
    pub cursor: i64,
}
