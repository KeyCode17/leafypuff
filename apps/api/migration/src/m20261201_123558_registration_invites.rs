use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const OWNER: &str = "a0000000-0000-4000-8000-000000000001";
const GRANTS: [&str; 2] = ["invite:read", "invite:write"];

#[derive(DeriveIden)]
enum RegistrationInvites {
    Table,
    Email,
    InvitedAt,
    InvitedBy,
    UsedAt,
}

#[derive(DeriveIden)]
enum Accounts {
    Table,
    Id,
}

fn grant_values() -> String {
    GRANTS
        .iter()
        .map(|permission| format!("('{OWNER}', '{permission}')"))
        .collect::<Vec<String>>()
        .join(", ")
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(RegistrationInvites::Table)
                    .col(
                        ColumnDef::new(RegistrationInvites::Email)
                            .text()
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(RegistrationInvites::InvitedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(ColumnDef::new(RegistrationInvites::InvitedBy).uuid().null())
                    .col(
                        ColumnDef::new(RegistrationInvites::UsedAt)
                            .timestamp_with_time_zone()
                            .null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(RegistrationInvites::Table, RegistrationInvites::InvitedBy)
                            .to(Accounts::Table, Accounts::Id)
                            .on_delete(ForeignKeyAction::SetNull),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .get_connection()
            .execute_unprepared(&format!(
                "INSERT INTO role_permissions (role_id, permission) VALUES {} \
                 ON CONFLICT (role_id, permission) DO NOTHING",
                grant_values()
            ))
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(&format!(
                "DELETE FROM role_permissions WHERE role_id = '{OWNER}' \
                 AND permission IN ('invite:read', 'invite:write')"
            ))
            .await?;
        manager
            .drop_table(Table::drop().table(RegistrationInvites::Table).to_owned())
            .await
    }
}
