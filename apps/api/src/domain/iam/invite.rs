use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invite {
    pub email: String,
    pub invited_at: DateTime<Utc>,
    pub invited_by: Option<Uuid>,
    pub used_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InviteOutcome {
    Created(Invite),
    Existing(Invite),
}

impl InviteOutcome {
    pub fn into_invite(self) -> Invite {
        match self {
            Self::Created(invite) | Self::Existing(invite) => invite,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InviteAction {
    pub actor_id: Uuid,
    pub email: String,
}
