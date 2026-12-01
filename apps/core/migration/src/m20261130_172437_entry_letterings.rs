use sea_orm_migration::prelude::*;

use crate::idens::Entries;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for column in [
            ColumnDef::new(Entries::Letterings)
                .binary()
                .null()
                .to_owned(),
            ColumnDef::new(Entries::LetteringsNonce)
                .binary()
                .null()
                .to_owned(),
            ColumnDef::new(Entries::LetteringsUpdatedAt)
                .string()
                .null()
                .to_owned(),
        ] {
            manager
                .alter_table(
                    Table::alter()
                        .table(Entries::Table)
                        .add_column(column)
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for column in [
            Entries::Letterings,
            Entries::LetteringsNonce,
            Entries::LetteringsUpdatedAt,
        ] {
            manager
                .alter_table(
                    Table::alter()
                        .table(Entries::Table)
                        .drop_column(column)
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}
