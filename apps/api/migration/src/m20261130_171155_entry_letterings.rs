use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[derive(DeriveIden)]
enum Entries {
    Table,
    LetteringsCiphertext,
    LetteringsNonce,
    LetteringsUpdatedAt,
    LetteringsDeviceId,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Entries::Table)
                    .add_column(
                        ColumnDef::new(Entries::LetteringsCiphertext)
                            .binary()
                            .null(),
                    )
                    .add_column(ColumnDef::new(Entries::LetteringsNonce).binary().null())
                    .add_column(
                        ColumnDef::new(Entries::LetteringsUpdatedAt)
                            .big_integer()
                            .null(),
                    )
                    .add_column(ColumnDef::new(Entries::LetteringsDeviceId).uuid().null())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Entries::Table)
                    .drop_column(Entries::LetteringsCiphertext)
                    .drop_column(Entries::LetteringsNonce)
                    .drop_column(Entries::LetteringsUpdatedAt)
                    .drop_column(Entries::LetteringsDeviceId)
                    .to_owned(),
            )
            .await
    }
}
