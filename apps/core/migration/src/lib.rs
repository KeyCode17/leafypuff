pub use sea_orm_migration::prelude::*;

mod idens;
mod m20260831_175427_init_schema;
mod m20260901_000001_vault;
mod m20260901_000002_sync_state;
mod m20260901_111329_normalise_sticker_coordinates;
mod m20260901_111606_device_slot;
mod m20260902_060439_photo_framing;
mod m20260902_093257_photo_placement;
mod m20260902_143831_profile;
mod m20260902_222812_placed_crop;
mod m20260903_071430_entry_deleted_at;
mod m20261130_172437_entry_letterings;
mod m20261130_213630_entry_character;
mod m20261130_214238_profile_favourite_character;

pub use idens::{Entries, Photos, Stickers, Tags};

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260831_175427_init_schema::Migration),
            Box::new(m20260901_000001_vault::Migration),
            Box::new(m20260901_000002_sync_state::Migration),
            Box::new(m20260901_111329_normalise_sticker_coordinates::Migration),
            Box::new(m20260901_111606_device_slot::Migration),
            Box::new(m20260902_060439_photo_framing::Migration),
            Box::new(m20260902_093257_photo_placement::Migration),
            Box::new(m20260902_143831_profile::Migration),
            Box::new(m20260902_222812_placed_crop::Migration),
            Box::new(m20260903_071430_entry_deleted_at::Migration),
            Box::new(m20261130_172437_entry_letterings::Migration),
            Box::new(m20261130_213630_entry_character::Migration),
            Box::new(m20261130_214238_profile_favourite_character::Migration),
        ]
    }
}
