use std::sync::Arc;

use chrono::Utc;
use tracing::instrument;

use crate::application::admin::access::{AdminAccess, iam_to_admin};
use crate::domain::admin::AdminError;
use crate::domain::iam::{Invite, InviteAction, InviteOutcome, InviteRepository, email};
use crate::domain::rbac::{AuditAction, Permission};

pub struct AddInvite {
    invites: Arc<dyn InviteRepository>,
    access: AdminAccess,
}

impl AddInvite {
    pub const fn new(invites: Arc<dyn InviteRepository>, access: AdminAccess) -> Self {
        Self { invites, access }
    }

    #[instrument(skip_all)]
    pub async fn execute(&self, action: InviteAction) -> Result<Invite, AdminError> {
        self.access
            .permit(action.actor_id, Permission::InviteWrite)
            .await?;
        let address = email::normalise(&action.email);
        if !email::is_usable(&address) {
            return Err(AdminError::InvalidEmail);
        }
        let outcome = self
            .invites
            .add(Invite {
                email: address.clone(),
                invited_at: Utc::now(),
                invited_by: Some(action.actor_id),
                used_at: None,
            })
            .await
            .map_err(iam_to_admin)?;
        if let InviteOutcome::Created(_) = outcome {
            self.access
                .record(action.actor_id, AuditAction::InviteAdded, address)
                .await?;
        }
        Ok(outcome.into_invite())
    }
}
