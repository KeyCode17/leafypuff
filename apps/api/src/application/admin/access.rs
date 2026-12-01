use std::sync::Arc;

use chrono::Utc;
use uuid::Uuid;

use crate::application::rbac::RbacServices;
use crate::domain::admin::AdminError;
use crate::domain::iam::IamError;
use crate::domain::rbac::{AuditAction, AuditEvent, AuditLog, Permission, RbacError};

#[derive(Clone)]
pub struct AdminAccess {
    pub audit: Arc<dyn AuditLog>,
    pub rbac: RbacServices,
}

impl AdminAccess {
    pub async fn permit(&self, actor_id: Uuid, permission: Permission) -> Result<(), AdminError> {
        self.rbac
            .require(actor_id, permission)
            .await
            .map_err(rbac_to_admin)
    }

    pub async fn record(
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

pub fn rbac_to_admin(error: RbacError) -> AdminError {
    match error {
        RbacError::Forbidden => AdminError::Forbidden,
        RbacError::RoleNotFound => AdminError::AccountNotFound,
        RbacError::Storage(reason) => AdminError::Storage(reason),
    }
}

pub fn iam_to_admin(error: IamError) -> AdminError {
    AdminError::Storage(error.to_string())
}
