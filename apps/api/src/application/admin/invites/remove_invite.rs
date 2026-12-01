use std::sync::Arc;

use tracing::instrument;

use crate::application::admin::access::{AdminAccess, iam_to_admin};
use crate::domain::admin::AdminError;
use crate::domain::iam::{InviteAction, InviteRepository, email};
use crate::domain::rbac::{AuditAction, Permission};

pub struct RemoveInvite {
    invites: Arc<dyn InviteRepository>,
    access: AdminAccess,
}

impl RemoveInvite {
    pub const fn new(invites: Arc<dyn InviteRepository>, access: AdminAccess) -> Self {
        Self { invites, access }
    }

    #[instrument(skip_all)]
    pub async fn execute(&self, action: InviteAction) -> Result<(), AdminError> {
        self.access
            .permit(action.actor_id, Permission::InviteWrite)
            .await?;
        let address = email::normalise(&action.email);
        let removed = self.invites.remove(&address).await.map_err(iam_to_admin)?;
        if !removed {
            return Err(AdminError::InviteNotFound);
        }
        self.access
            .record(action.actor_id, AuditAction::InviteRemoved, String::new())
            .await
    }
}
