use std::sync::Arc;

use uuid::Uuid;

use crate::domain::sync::{
    ConflictSink, EncryptedField, EntryRecord, EntryStore, FieldEnvelope, SyncError, resolve_field,
};

pub struct ApplyChangeSet {
    entries: Arc<dyn EntryStore>,
    conflicts: Arc<dyn ConflictSink>,
}

impl ApplyChangeSet {
    pub const fn new(entries: Arc<dyn EntryStore>, conflicts: Arc<dyn ConflictSink>) -> Self {
        Self { entries, conflicts }
    }

    pub async fn execute(&self, account_id: Uuid, incoming: EntryRecord) -> Result<i64, SyncError> {
        if incoming.account_id != account_id {
            return Err(SyncError::Forbidden);
        }
        let held = self.entries.load(account_id, incoming.id).await?;

        let title = resolve_field(
            incoming.id,
            EncryptedField::Title,
            held.as_ref().map(|row| row.title.clone()),
            incoming.title.clone(),
        );
        let body = resolve_field(
            incoming.id,
            EncryptedField::Body,
            held.as_ref().map(|row| row.body.clone()),
            incoming.body.clone(),
        );

        let held_letterings = held.as_ref().and_then(|row| row.letterings.clone());
        let letterings = incoming
            .letterings
            .clone()
            .filter(|pushed| !same_version(held_letterings.as_ref(), pushed))
            .map(|pushed| {
                resolve_field(
                    incoming.id,
                    EncryptedField::Letterings,
                    held_letterings.clone(),
                    pushed,
                )
            });

        let incoming_carries_a_winner = carried_the_winner(&title.winner, &incoming.title)
            || carried_the_winner(&body.winner, &incoming.body)
            || letterings.as_ref().is_some_and(|resolved| {
                incoming
                    .letterings
                    .as_ref()
                    .is_some_and(|pushed| carried_the_winner(&resolved.winner, pushed))
            });
        let (merged_letterings, letterings_conflict) = match letterings {
            Some(resolved) => (Some(resolved.winner), resolved.conflict),
            None => (held_letterings, None),
        };

        let held_character = held.as_ref().and_then(|row| row.character);
        let pushed_character = incoming.character;
        let revision = self.entries.next_revision().await?;
        let mut merged = EntryRecord {
            revision,
            deleted_at_ms: tombstone(held.as_ref(), &incoming),
            title: title.winner,
            body: body.winner,
            letterings: merged_letterings,
            ..metadata(held, incoming, incoming_carries_a_winner)
        };
        if pushed_character.is_none() {
            merged.character = held_character;
        }
        self.entries.upsert(merged).await?;

        for conflict in [title.conflict, body.conflict, letterings_conflict]
            .into_iter()
            .flatten()
        {
            self.conflicts.record(account_id, conflict).await?;
        }
        Ok(revision)
    }
}

fn same_version(held: Option<&FieldEnvelope>, pushed: &FieldEnvelope) -> bool {
    held.is_some_and(|stored| stored.updated_at_ms == pushed.updated_at_ms)
}

fn carried_the_winner(winner: &FieldEnvelope, pushed: &FieldEnvelope) -> bool {
    winner.device_id == pushed.device_id && winner.updated_at_ms == pushed.updated_at_ms
}

fn metadata(
    held: Option<EntryRecord>,
    incoming: EntryRecord,
    incoming_carries_a_winner: bool,
) -> EntryRecord {
    match held {
        Some(held) if !incoming_carries_a_winner => held,
        _ => incoming,
    }
}

fn tombstone(held: Option<&EntryRecord>, incoming: &EntryRecord) -> Option<i64> {
    match (
        held.and_then(|row| row.deleted_at_ms),
        incoming.deleted_at_ms,
    ) {
        (Some(held_at), Some(incoming_at)) => Some(held_at.min(incoming_at)),
        (Some(held_at), None) => Some(held_at),
        (None, incoming_at) => incoming_at,
    }
}
