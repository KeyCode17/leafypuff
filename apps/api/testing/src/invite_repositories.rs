use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use leafypuff_api::domain::iam::{IamError, Invite, InviteOutcome, InviteRepository};

#[derive(Clone, Default)]
pub struct InMemoryInvites {
    rows: Arc<Mutex<Vec<Invite>>>,
}

impl InMemoryInvites {
    pub fn put(&self, invite: Invite) {
        self.rows
            .lock()
            .expect("the invite lock holds")
            .push(invite);
    }

    pub fn get(&self, email: &str) -> Option<Invite> {
        self.rows
            .lock()
            .expect("the invite lock holds")
            .iter()
            .find(|held| held.email == email)
            .cloned()
    }
}

#[async_trait]
impl InviteRepository for InMemoryInvites {
    async fn find(&self, email: &str) -> Result<Option<Invite>, IamError> {
        Ok(self.get(email))
    }

    async fn list(&self) -> Result<Vec<Invite>, IamError> {
        let mut held = self.rows.lock().expect("the invite lock holds").clone();
        held.sort_by_key(|invite| std::cmp::Reverse(invite.invited_at));
        Ok(held)
    }

    async fn add(&self, invite: Invite) -> Result<InviteOutcome, IamError> {
        if let Some(existing) = self.get(&invite.email) {
            return Ok(InviteOutcome::Existing(existing));
        }
        self.put(invite.clone());
        Ok(InviteOutcome::Created(invite))
    }

    async fn remove(&self, email: &str) -> Result<bool, IamError> {
        let mut rows = self.rows.lock().expect("the invite lock holds");
        let before = rows.len();
        rows.retain(|held| held.email != email);
        Ok(rows.len() != before)
    }

    async fn mark_used(&self, email: &str, at: DateTime<Utc>) -> Result<(), IamError> {
        let mut rows = self.rows.lock().expect("the invite lock holds");
        if let Some(held) = rows
            .iter_mut()
            .find(|held| held.email == email && held.used_at.is_none())
        {
            held.used_at = Some(at);
        }
        Ok(())
    }
}
