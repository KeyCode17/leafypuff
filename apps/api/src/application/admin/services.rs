use std::sync::Arc;

use chrono::Utc;
use uuid::Uuid;

use crate::domain::iam::{IamError, Invite, InviteRepository, email};

use crate::domain::admin::{
    AccountDirectory, AccountSummary, AdminError, DIRECTORY_PAGE_SIZE, ServiceMetrics,
    ServiceOverview,
};
use crate::domain::rbac::{AuditAction, AuditEvent, AuditLog, Permission, RbacError};

use crate::application::rbac::RbacServices;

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

    pub async fn list_invites(&self, actor_id: Uuid) -> Result<Vec<Invite>, AdminError> {
        self.permitted(actor_id, Permission::InviteRead).await?;
        self.invites.list().await.map_err(iam_to_admin)
    }

    pub async fn add_invite(&self, actor_id: Uuid, raw: &str) -> Result<Invite, AdminError> {
        self.permitted(actor_id, Permission::InviteWrite).await?;
        let address = email::normalise(raw);
        if !usable_address(&address) {
            return Err(AdminError::InvalidEmail);
        }
        if let Some(existing) = self.invites.find(&address).await.map_err(iam_to_admin)? {
            return Ok(existing);
        }
        let stored = self
            .invites
            .add(Invite {
                email: address.clone(),
                invited_at: Utc::now(),
                invited_by: Some(actor_id),
                used_at: None,
            })
            .await
            .map_err(iam_to_admin)?;
        self.audit_detail(actor_id, AuditAction::InviteAdded, address)
            .await?;
        Ok(stored)
    }

    pub async fn remove_invite(&self, actor_id: Uuid, raw: &str) -> Result<(), AdminError> {
        self.permitted(actor_id, Permission::InviteWrite).await?;
        let address = email::normalise(raw);
        if !self.invites.remove(&address).await.map_err(iam_to_admin)? {
            return Err(AdminError::InviteNotFound);
        }
        self.audit_detail(actor_id, AuditAction::InviteRemoved, address)
            .await
    }

    async fn permitted(&self, actor_id: Uuid, permission: Permission) -> Result<(), AdminError> {
        self.rbac
            .require(actor_id, permission)
            .await
            .map_err(rbac_to_admin)
    }

    async fn record(
        &self,
        actor_id: Uuid,
        action: AuditAction,
        account_id: Uuid,
    ) -> Result<(), AdminError> {
        self.audit_detail(actor_id, action, account_id.to_string())
            .await
    }

    async fn audit_detail(
        &self,
        actor_id: Uuid,
        action: AuditAction,
        detail: String,
    ) -> Result<(), AdminError> {
        self.audit
            .record(AuditEvent {
                id: Uuid::new_v4(),
                actor_id,
                action,
                subject_id: None,
                detail,
                recorded_at_ms: Utc::now().timestamp_millis(),
            })
            .await
            .map_err(rbac_to_admin)
    }
}

fn usable_address(address: &str) -> bool {
    if address.chars().any(char::is_whitespace) {
        return false;
    }
    let mut parts = address.split('@');
    matches!(
        (parts.next(), parts.next(), parts.next()),
        (Some(local), Some(domain), None) if !local.is_empty() && !domain.is_empty()
    )
}

fn iam_to_admin(error: IamError) -> AdminError {
    AdminError::Storage(error.to_string())
}

fn rbac_to_admin(error: RbacError) -> AdminError {
    match error {
        RbacError::Forbidden => AdminError::Forbidden,
        RbacError::RoleNotFound => AdminError::AccountNotFound,
        RbacError::Storage(reason) => AdminError::Storage(reason),
    }
}
