use std::sync::Arc;

use tracing::instrument;
use uuid::Uuid;

use crate::application::admin::access::{AdminAccess, iam_to_admin};
use crate::domain::admin::AdminError;
use crate::domain::iam::{Invite, InviteRepository};
use crate::domain::rbac::Permission;

pub struct ListInvites {
    invites: Arc<dyn InviteRepository>,
    access: AdminAccess,
}

impl ListInvites {
    pub const fn new(invites: Arc<dyn InviteRepository>, access: AdminAccess) -> Self {
        Self { invites, access }
    }

    #[instrument(skip_all)]
    pub async fn execute(&self, actor_id: Uuid) -> Result<Vec<Invite>, AdminError> {
        self.access.permit(actor_id, Permission::InviteRead).await?;
        self.invites.list().await.map_err(iam_to_admin)
    }
}
