#![cfg(feature = "sync")]

use leafypuff_core::infrastructure::db;
use leafypuff_core::infrastructure::entity::{entries, stickers, tags};
use leafypuff_core::infrastructure::sync_outbox::{Carried, InboundSticker, SyncOutbox};
use sea_orm::{ActiveValue, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};

const ENTRY_ID: &str = "3f2a91c0-0000-4000-8000-0000000000ee";
const STAMP: &str = "2026-09-01T08:00:00+00:00";

async fn outbox() -> (tempfile::TempDir, DatabaseConnection, SyncOutbox) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir
        .path()
        .join("diary.sqlite")
        .to_string_lossy()
        .into_owned();
    let connection = db::open(&path).await.expect("a temp file opens");
    db::run_migrations(&connection)
        .await
        .expect("migrations apply");
    let outbox = SyncOutbox::new(connection.clone());
    (dir, connection, outbox)
}

fn inbound_entry() -> entries::ActiveModel {
    entries::ActiveModel {
        character: ActiveValue::Set(None),
        id: ActiveValue::Set(ENTRY_ID.to_owned()),
        date: ActiveValue::Set("2026-09-01".to_owned()),
        mood: ActiveValue::Set("calm".to_owned()),
        title: ActiveValue::Set(vec![1, 2, 3]),
        title_nonce: ActiveValue::Set(Some(vec![7; 24])),
        body: ActiveValue::Set(vec![4, 5, 6]),
        body_nonce: ActiveValue::Set(Some(vec![8; 24])),
        revision: ActiveValue::Set(0),
        weather: ActiveValue::Set(Some("sunny".to_owned())),
        location: ActiveValue::Set(Some("home".to_owned())),
        created_at: ActiveValue::Set(STAMP.to_owned()),
        updated_at: ActiveValue::Set(STAMP.to_owned()),
        synced_at: ActiveValue::Set(Some(STAMP.to_owned())),
        deleted_at: ActiveValue::Set(None),
        letterings: ActiveValue::NotSet,
        letterings_nonce: ActiveValue::NotSet,
        letterings_updated_at: ActiveValue::NotSet,
    }
}

fn carried(labels: &[&str], stickers: Vec<InboundSticker>) -> Carried {
    Carried {
        character: true,
        entry_id: ENTRY_ID.to_owned(),
        tags: labels.iter().map(|tag| (*tag).to_owned()).collect(),
        stickers,
        photos: Vec::new(),
        letterings: false,
    }
}

fn sticker(key: &str) -> InboundSticker {
    InboundSticker {
        key: key.to_owned(),
        kind: "Heart".to_owned(),
        x: 0.25,
        y: 0.5,
        size: 64.0,
        rotation: 0.0,
    }
}

async fn stored_tags(connection: &DatabaseConnection) -> Vec<String> {
    let mut held: Vec<String> = tags::Entity::find()
        .filter(tags::Column::EntryId.eq(ENTRY_ID.to_owned()))
        .all(connection)
        .await
        .expect("the tags read")
        .into_iter()
        .map(|row| row.tag)
        .collect();
    held.sort();
    held
}

async fn stored_stickers(connection: &DatabaseConnection) -> Vec<String> {
    let mut held: Vec<String> = stickers::Entity::find()
        .filter(stickers::Column::EntryId.eq(ENTRY_ID.to_owned()))
        .all(connection)
        .await
        .expect("the stickers read")
        .into_iter()
        .map(|row| row.id)
        .collect();
    held.sort();
    held
}

#[tokio::test]
async fn an_accepted_entry_keeps_its_tags_stickers_weather_and_location() {
    let (_dir, connection, outbox) = outbox().await;

    outbox
        .accept(
            inbound_entry(),
            &carried(&["#rain", "#home"], vec![sticker("heart-0")]),
        )
        .await
        .expect("the entry is accepted");

    let row = entries::Entity::find_by_id(ENTRY_ID.to_owned())
        .one(&connection)
        .await
        .expect("the entry reads")
        .expect("the entry is there");

    assert_eq!(row.weather, Some("sunny".to_owned()));
    assert_eq!(row.location, Some("home".to_owned()));
    assert_eq!(stored_tags(&connection).await, vec!["#home", "#rain"]);
    assert_eq!(stored_stickers(&connection).await, vec!["heart-0"]);
}

#[tokio::test]
async fn a_second_arrival_replaces_the_tags_and_stickers_rather_than_adding_to_them() {
    let (_dir, connection, outbox) = outbox().await;

    outbox
        .accept(
            inbound_entry(),
            &carried(
                &["#rain", "#home"],
                vec![sticker("heart-0"), sticker("star-1")],
            ),
        )
        .await
        .expect("the first arrival");
    outbox
        .accept(
            inbound_entry(),
            &carried(&["#home"], vec![sticker("star-1")]),
        )
        .await
        .expect("the second arrival");

    assert_eq!(stored_tags(&connection).await, vec!["#home"]);
    assert_eq!(stored_stickers(&connection).await, vec!["star-1"]);
}

#[tokio::test]
async fn a_deleted_entry_goes_out_as_a_tombstone_and_then_leaves_the_store() {
    let (_dir, connection, outbox) = outbox().await;
    outbox
        .accept(inbound_entry(), &carried(&["quiet"], vec![]))
        .await
        .expect("the entry is accepted");
    entries::Entity::update_many()
        .col_expr(
            entries::Column::DeletedAt,
            "2026-09-02T09:00:00+00:00".into(),
        )
        .col_expr(
            entries::Column::UpdatedAt,
            "2026-09-02T09:00:00+00:00".into(),
        )
        .filter(entries::Column::Id.eq(ENTRY_ID.to_owned()))
        .exec(&connection)
        .await
        .expect("the entry is soft-deleted");

    let pending = outbox.pending().await.expect("the outbox reads");
    assert_eq!(pending.len(), 1);
    assert!(
        pending[0].deleted_at_ms.is_some(),
        "a soft-deleted entry must go out as a tombstone"
    );

    outbox
        .mark_synced(&[pending[0].id])
        .await
        .expect("the push is recorded");
    let left = entries::Entity::find_by_id(ENTRY_ID.to_owned())
        .one(&connection)
        .await
        .expect("the entry reads");
    assert!(left.is_none(), "a pushed tombstone leaves nothing behind");
    assert!(stored_tags(&connection).await.is_empty());
}

#[tokio::test]
async fn a_tombstone_pulled_from_the_server_forgets_the_entry_and_its_children() {
    let (_dir, connection, outbox) = outbox().await;
    outbox
        .accept(
            inbound_entry(),
            &carried(&["quiet", "tea"], vec![sticker("heart-0")]),
        )
        .await
        .expect("the entry is accepted");
    assert_eq!(stored_tags(&connection).await.len(), 2);

    outbox
        .forget_entry(ENTRY_ID)
        .await
        .expect("the tombstone is applied");

    let left = entries::Entity::find_by_id(ENTRY_ID.to_owned())
        .one(&connection)
        .await
        .expect("the entry reads");
    assert!(left.is_none());
    assert!(stored_tags(&connection).await.is_empty());
    assert!(stored_stickers(&connection).await.is_empty());
}

#[tokio::test]
async fn a_pull_without_letterings_keeps_local_headers() {
    let (_dir, connection, outbox) = outbox().await;
    let local = entries::ActiveModel {
        letterings: ActiveValue::Set(Some(vec![5, 5, 5])),
        letterings_nonce: ActiveValue::Set(Some(vec![6; 24])),
        letterings_updated_at: ActiveValue::Set(Some(STAMP.to_owned())),
        ..inbound_entry()
    };
    outbox
        .accept(
            local,
            &Carried {
                letterings: true,
                ..carried(&[], Vec::new())
            },
        )
        .await
        .expect("the local entry lands");

    outbox
        .accept(inbound_entry(), &carried(&[], Vec::new()))
        .await
        .expect("the pulled entry is accepted");

    let row = entries::Entity::find_by_id(ENTRY_ID.to_owned())
        .one(&connection)
        .await
        .expect("the entry reads")
        .expect("the entry is there");
    assert_eq!(row.letterings, Some(vec![5, 5, 5]));
    assert_eq!(row.letterings_updated_at.as_deref(), Some(STAMP));
}
