pub use sea_orm_migration::prelude::*;

mod m20260901_000001_accounts;
mod m20260901_000002_otp_codes;
mod m20260901_000003_sync_entries;
mod m20260901_000004_sync_state;
mod m20260901_000005_sync_conflicts;
mod m20260901_000006_media_objects;
mod m20260901_000007_rbac;
mod m20260901_000008_role_grants;
mod m20260901_000009_audit;
mod m20260901_000010_account_suspension;
mod m20260901_000011_catalog;
mod m20260901_000013_data_requests;
mod m20260901_000014_release_and_campaigns;
mod m20260901_112525_entry_photo_refs;
mod m20260901_130408_entry_weather_and_location;
mod m20260902_051706_account_pending_email;
mod m20260902_143831_account_profile;
mod m20261130_171155_entry_letterings;
mod m20261130_213036_entry_character;
mod m20261201_123558_registration_invites;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260901_000001_accounts::Migration),
            Box::new(m20260901_000002_otp_codes::Migration),
            Box::new(m20260901_000003_sync_entries::Migration),
            Box::new(m20260901_000004_sync_state::Migration),
            Box::new(m20260901_000005_sync_conflicts::Migration),
            Box::new(m20260901_000006_media_objects::Migration),
            Box::new(m20260901_000007_rbac::Migration),
            Box::new(m20260901_000008_role_grants::Migration),
            Box::new(m20260901_000009_audit::Migration),
            Box::new(m20260901_000010_account_suspension::Migration),
            Box::new(m20260901_000011_catalog::Migration),
            Box::new(m20260901_000013_data_requests::Migration),
            Box::new(m20260901_000014_release_and_campaigns::Migration),
            Box::new(m20260901_112525_entry_photo_refs::Migration),
            Box::new(m20260901_130408_entry_weather_and_location::Migration),
            Box::new(m20260902_051706_account_pending_email::Migration),
            Box::new(m20260902_143831_account_profile::Migration),
            Box::new(m20261130_171155_entry_letterings::Migration),
            Box::new(m20261130_213036_entry_character::Migration),
            Box::new(m20261201_123558_registration_invites::Migration),
        ]
    }
}
