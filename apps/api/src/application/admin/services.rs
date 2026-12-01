use std::sync::Arc;

use chrono::Utc;
use uuid::Uuid;

use crate::domain::admin::{
    AccountDirectory, AccountSummary, AdminError, DIRECTORY_PAGE_SIZE, ServiceMetrics,
    ServiceOverview,
};
use crate::domain::iam::InviteRepository;
use crate::domain::rbac::{AuditAction, AuditLog, Permission};

use crate::application::rbac::RbacServices;

use super::access::AdminAccess;
use super::invites::{AddInvite, ListInvites, RemoveInvite};

const ROLLING_DAY_MS: i64 = 24 * 60 * 60 * 1_000;

#[derive(Clone)]
pub struct AdminServices {
    pub directory: Arc<dyn AccountDirectory>,
    pub metrics: Arc<dyn ServiceMetrics>,
    pub audit: Arc<dyn AuditLog>,
    pub invites: Arc<dyn InviteRepository>,
    pub rbac: RbacServices,
}

impl AdminServices {
    pub fn list_invites(&self) -> ListInvites {
        ListInvites::new(Arc::clone(&self.invites), self.access())
    }

    pub fn add_invite(&self) -> AddInvite {
        AddInvite::new(Arc::clone(&self.invites), self.access())
    }

    pub fn remove_invite(&self) -> RemoveInvite {
        RemoveInvite::new(Arc::clone(&self.invites), self.access())
    }

    pub async fn overview(&self, actor_id: Uuid) -> Result<ServiceOverview, AdminError> {
        self.permitted(actor_id, Permission::EntryCountRead).await?;
        let since = Utc::now().timestamp_millis() - ROLLING_DAY_MS;
        self.metrics.overview(since).await
    }

    pub async fn list(&self, actor_id: Uuid) -> Result<Vec<AccountSummary>, AdminError> {
        self.permitted(actor_id, Permission::AccountList).await?;
        self.directory.summaries(DIRECTORY_PAGE_SIZE).await
    }

    pub async fn read(
        &self,
        actor_id: Uuid,
        account_id: Uuid,
    ) -> Result<AccountSummary, AdminError> {
        self.permitted(actor_id, Permission::AccountRead).await?;
        self.directory.summary(account_id).await
    }

    pub async fn suspend(&self, actor_id: Uuid, account_id: Uuid) -> Result<(), AdminError> {
        self.permitted(actor_id, Permission::AccountSuspend).await?;
        self.directory
            .set_suspended(account_id, Some(Utc::now()))
            .await?;
        self.record(actor_id, AuditAction::AccountSuspended, account_id)
            .await
    }

    pub async fn restore(&self, actor_id: Uuid, account_id: Uuid) -> Result<(), AdminError> {
        self.permitted(actor_id, Permission::AccountRestore).await?;
        self.directory.set_suspended(account_id, None).await?;
        self.record(actor_id, AuditAction::AccountRestored, account_id)
            .await
    }

    fn access(&self) -> AdminAccess {
        AdminAccess {
            audit: Arc::clone(&self.audit),
            rbac: self.rbac.clone(),
        }
    }

    async fn permitted(&self, actor_id: Uuid, permission: Permission) -> Result<(), AdminError> {
        self.access().permit(actor_id, permission).await
    }

    async fn record(
        &self,
        actor_id: Uuid,
        action: AuditAction,
        account_id: Uuid,
    ) -> Result<(), AdminError> {
        self.access()
            .record(actor_id, action, account_id.to_string())
            .await
    }
}
