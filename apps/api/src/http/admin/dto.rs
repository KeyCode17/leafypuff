use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::http::validated::ValidatedBody;

#[derive(Serialize)]
pub struct AccountSummaryResponse {
    pub account_id: Uuid,
    pub email: String,
    pub verified: bool,
    pub suspended: bool,
    pub entry_count: i64,
    pub first_entry_date: Option<String>,
    pub last_entry_date: Option<String>,
    pub media_object_count: i64,
    pub media_bytes: i64,
}

#[derive(Serialize)]
pub struct OverviewResponse {
    pub account_count: i64,
    pub verified_account_count: i64,
    pub suspended_account_count: i64,
    pub entry_count: i64,
    pub tombstoned_entry_count: i64,
    pub device_count: i64,
    pub devices_synced_last_day: i64,
    pub field_conflict_count: i64,
    pub media_object_count: i64,
    pub media_bytes: i64,
}

#[derive(Serialize)]
pub struct InviteResponse {
    pub email: String,
    pub invited_at_ms: i64,
    pub invited_by: Option<Uuid>,
    pub used_at_ms: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddInviteRequest {
    pub email: String,
}

impl ValidatedBody for AddInviteRequest {
    fn validate(&self) -> Result<(), &'static str> {
        Ok(())
    }
}
