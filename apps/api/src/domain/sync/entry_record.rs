use leafypuff_core::domain::{Character, Mood};
use uuid::Uuid;

use super::envelope::FieldEnvelope;
use super::field::EncryptedField;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryRecord {
    pub id: Uuid,
    pub account_id: Uuid,
    pub date: String,
    pub mood: Mood,
    pub tags: Vec<String>,
    pub sticker_placements: String,
    pub photo_refs: String,
    pub weather: Option<String>,
    pub location: Option<String>,
    pub revision: i64,
    pub device_updated_at_ms: i64,
    pub deleted_at_ms: Option<i64>,
    pub title: FieldEnvelope,
    pub body: FieldEnvelope,
    pub letterings: Option<FieldEnvelope>,
    pub character: Option<Character>,
}

impl EntryRecord {
    pub const fn is_tombstoned(&self) -> bool {
        self.deleted_at_ms.is_some()
    }

    pub const fn field(&self, field: EncryptedField) -> Option<&FieldEnvelope> {
        match field {
            EncryptedField::Title => Some(&self.title),
            EncryptedField::Body => Some(&self.body),
            EncryptedField::Letterings => self.letterings.as_ref(),
        }
    }

    pub const fn field_mut(&mut self, field: EncryptedField) -> Option<&mut FieldEnvelope> {
        match field {
            EncryptedField::Title => Some(&mut self.title),
            EncryptedField::Body => Some(&mut self.body),
            EncryptedField::Letterings => self.letterings.as_mut(),
        }
    }
}
