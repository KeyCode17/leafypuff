#![cfg(feature = "sqlite")]

use chrono::{NaiveDate, TimeZone, Utc};
use leafypuff_core::domain::crypto::ContentKey;
use leafypuff_core::domain::{
    Character, Entry, EntryId, EntryRepository, Location, Mood, PhotoRef, PlacedSticker, Sticker,
    Weather,
};
use leafypuff_core::infrastructure::SqliteEntryRepository;
use leafypuff_core::infrastructure::VaultSealer;
use leafypuff_core::infrastructure::db;
use leafypuff_core::infrastructure::entity::{entries, photos, stickers, tags};
use sea_orm::{ActiveModelTrait, ActiveValue, DatabaseConnection, EntityTrait};

async fn repository() -> (
    tempfile::TempDir,
    DatabaseConnection,
    SqliteEntryRepository<VaultSealer>,
) {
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
    let repository = SqliteEntryRepository::new(connection.clone(), unlocked_sealer());
    (dir, connection, repository)
}

fn entry(day: u32, title: &str) -> Entry {
    let at = Utc.with_ymd_and_hms(2026, 8, day, 8, 0, 0).unwrap();
    Entry {
        foreign_character: None,
        foreign_stickers: Vec::new(),
        character: leafypuff_core::domain::Character::Bunny,
        id: EntryId::new(),
        date: NaiveDate::from_ymd_opt(2026, 8, day).expect("a real date"),
        mood: Mood::Loved,
        title: title.to_owned(),
        body: "Tea on the balcony.".to_owned(),
        tags: vec!["#slowday".to_owned(), "#tea".to_owned()],
        weather: Some(Weather::Sunny),
        location: Some(Location::Home),
        photos: vec![PhotoRef {
            id: format!("photo-{day}"),
            path: format!("/photos/{day}.jpg"),
            ordinal: 0,
            taken_at: Some(at),
        }],
        stickers: vec![PlacedSticker::new(
            format!("sticker-{day}"),
            Sticker::BunSleep,
            12.5,
            48.25,
            64.0,
            90.0,
        )],
        letterings: Vec::new(),
        letterings_updated_at: None,
        created_at: at,
        updated_at: at,
    }
}

#[tokio::test]
async fn save_then_list_desc_returns_newest_first() {
    let (_dir, _connection, repository) = repository().await;
    repository.save(entry(29, "Oldest")).await.expect("saves");
    repository.save(entry(31, "Newest")).await.expect("saves");
    repository.save(entry(30, "Middle")).await.expect("saves");

    let listed = repository.list_desc(10).await.expect("lists");
    let titles: Vec<&str> = listed.iter().map(|found| found.title.as_str()).collect();
    assert_eq!(titles, vec!["Newest", "Middle", "Oldest"]);

    let newest = listed.first().expect("at least one entry");
    assert_eq!(newest.mood, Mood::Loved);
    assert_eq!(newest.weather, Some(Weather::Sunny));
    assert_eq!(newest.tags.len(), 2);
    assert_eq!(newest.stickers.len(), 1);
    assert_eq!(newest.cover().map(|photo| photo.ordinal), Some(0));
}

#[tokio::test]
async fn in_range_and_on_date_read_the_same_shape() {
    let (_dir, _connection, repository) = repository().await;
    let target = entry(30, "Middle");
    let id = target.id;
    repository.save(entry(29, "Oldest")).await.expect("saves");
    repository.save(target).await.expect("saves");
    repository.save(entry(31, "Newest")).await.expect("saves");

    let ranged = repository
        .in_range(
            NaiveDate::from_ymd_opt(2026, 8, 30).expect("a real date"),
            NaiveDate::from_ymd_opt(2026, 8, 31).expect("a real date"),
        )
        .await
        .expect("reads a range");
    assert_eq!(ranged.len(), 2);

    let on_day = repository
        .on_date(NaiveDate::from_ymd_opt(2026, 8, 30).expect("a real date"))
        .await
        .expect("reads a day");
    assert_eq!(on_day.len(), 1);

    let by_id = repository
        .by_id(id)
        .await
        .expect("reads by id")
        .expect("the entry exists");
    assert_eq!(on_day.first(), Some(&by_id));
}

#[tokio::test]
async fn cascade_delete_removes_child_rows() {
    let (_dir, connection, repository) = repository().await;
    let saved = repository.save(entry(31, "Newest")).await.expect("saves");

    entries::Entity::delete_by_id(saved.id.to_text())
        .exec(&connection)
        .await
        .expect("the parent row deletes");

    assert!(
        photos::Entity::find()
            .all(&connection)
            .await
            .expect("photos read")
            .is_empty()
    );
    assert!(
        stickers::Entity::find()
            .all(&connection)
            .await
            .expect("stickers read")
            .is_empty()
    );
    assert!(
        tags::Entity::find()
            .all(&connection)
            .await
            .expect("tags read")
            .is_empty()
    );
}

#[tokio::test]
async fn delete_all_leaves_four_empty_tables() {
    let (_dir, connection, repository) = repository().await;
    repository.save(entry(30, "Middle")).await.expect("saves");
    repository.save(entry(31, "Newest")).await.expect("saves");

    repository.delete_all().await.expect("truncates");

    assert!(
        entries::Entity::find()
            .all(&connection)
            .await
            .expect("entries read")
            .is_empty()
    );
    assert!(
        photos::Entity::find()
            .all(&connection)
            .await
            .expect("photos read")
            .is_empty()
    );
    assert!(
        stickers::Entity::find()
            .all(&connection)
            .await
            .expect("stickers read")
            .is_empty()
    );
    assert!(
        tags::Entity::find()
            .all(&connection)
            .await
            .expect("tags read")
            .is_empty()
    );
}

fn unlocked_sealer() -> VaultSealer {
    let sealer = VaultSealer::new();
    sealer
        .unlock(ContentKey::generate().expect("a content key"))
        .expect("the sealer unlocks");
    sealer
}

fn lettered(text: &str) -> leafypuff_core::domain::LetteringItem {
    use leafypuff_core::domain::{LetteringItem, StyleRun, TextLettering};
    let length = u32::try_from(text.chars().count()).expect("short text");
    LetteringItem::Text(TextLettering {
        key: format!("key-{text}"),
        text: text.to_owned(),
        runs: vec![StyleRun {
            start: 0,
            end: length,
            font: "pacifico".to_owned(),
            effect: "highlight".to_owned(),
            color: 0xFFC2_459B,
            upper: false,
            extra: serde_json::Map::new(),
        }],
        frame: "banner".to_owned(),
        frame_color: 0xFF8B_9A5F,
        x: 0.25,
        y: 0.5,
        scale: 1.5,
        rotation: 12.0,
        extra: serde_json::Map::new(),
    })
}

fn with_headers(day: u32, items: Vec<leafypuff_core::domain::LetteringItem>) -> Entry {
    let base = entry(day, "Headed");
    Entry {
        letterings: items,
        letterings_updated_at: Some(base.updated_at),
        ..base
    }
}

#[tokio::test]
async fn headers_survive_save_and_reload() {
    let (_dir, _connection, repository) = repository().await;
    let saved = with_headers(20, vec![lettered("Friday"), lettered("hi🙂")]);

    repository.save(saved.clone()).await.expect("saves");
    let found = repository
        .by_id(saved.id)
        .await
        .expect("reads")
        .expect("exists");

    assert_eq!(found.letterings, saved.letterings);
    assert_eq!(found.letterings_updated_at, saved.letterings_updated_at);
}

#[tokio::test]
async fn removing_every_header_stores_an_empty_sealed_list() {
    let (_dir, connection, repository) = repository().await;
    let first = with_headers(21, vec![lettered("Friday")]);
    repository.save(first.clone()).await.expect("saves");
    let later = first.updated_at + chrono::Duration::minutes(5);

    repository
        .save(Entry {
            letterings: Vec::new(),
            letterings_updated_at: Some(later),
            updated_at: later,
            ..first.clone()
        })
        .await
        .expect("saves");

    let row = entries::Entity::find_by_id(first.id.to_text())
        .one(&connection)
        .await
        .expect("reads")
        .expect("exists");
    assert!(row.letterings.is_some());
    let found = repository
        .by_id(first.id)
        .await
        .expect("reads")
        .expect("exists");
    assert!(found.letterings.is_empty());
    assert_eq!(found.letterings_updated_at, Some(later));
}

#[tokio::test]
async fn an_entry_that_never_had_headers_stores_null() {
    let (_dir, connection, repository) = repository().await;
    let plain = entry(22, "Plain");
    repository.save(plain.clone()).await.expect("saves");

    let row = entries::Entity::find_by_id(plain.id.to_text())
        .one(&connection)
        .await
        .expect("reads")
        .expect("exists");
    assert!(row.letterings.is_none());
    assert!(row.letterings_updated_at.is_none());
}

#[tokio::test]
async fn a_cat_entry_reads_back_as_cat() {
    let (_dir, connection, repository) = repository().await;
    let cat = Entry {
        character: Character::Cat,
        ..entry(23, "Cat day")
    };
    repository.save(cat.clone()).await.expect("saves");

    let found = repository
        .by_id(cat.id)
        .await
        .expect("reads")
        .expect("exists");
    assert_eq!(found.character, Character::Cat);
    let row = entries::Entity::find_by_id(cat.id.to_text())
        .one(&connection)
        .await
        .expect("reads")
        .expect("exists");
    assert_eq!(row.character.as_deref(), Some("cat"));
}

async fn stored_character(raw: Option<&str>) -> Character {
    let (_dir, connection, repository) = repository().await;
    let saved = entry(24, "Old row");
    repository.save(saved.clone()).await.expect("saves");
    entries::ActiveModel {
        id: ActiveValue::Unchanged(saved.id.to_text()),
        character: ActiveValue::Set(raw.map(str::to_owned)),
        ..Default::default()
    }
    .update(&connection)
    .await
    .expect("the raw column changes");
    repository
        .by_id(saved.id)
        .await
        .expect("the entry still reads")
        .expect("exists")
        .character
}

#[tokio::test]
async fn an_old_row_reads_as_bunny() {
    assert_eq!(stored_character(None).await, Character::Bunny);
}

#[tokio::test]
async fn an_unknown_character_reads_as_bunny() {
    assert_eq!(stored_character(Some("dragon")).await, Character::Bunny);
}

async fn with_a_dragon_sticker() -> (
    tempfile::TempDir,
    DatabaseConnection,
    SqliteEntryRepository<VaultSealer>,
    Entry,
) {
    let (dir, connection, repository) = repository().await;
    let saved = entry(25, "Dragon day");
    repository.save(saved.clone()).await.expect("saves");
    stickers::Entity::insert(stickers::ActiveModel {
        id: ActiveValue::Set("dragon-1".to_owned()),
        entry_id: ActiveValue::Set(saved.id.to_text()),
        kind: ActiveValue::Set("dragonWave".to_owned()),
        x: ActiveValue::Set(0.3),
        y: ActiveValue::Set(0.7),
        size: ActiveValue::Set(80.0),
        rotation: ActiveValue::Set(15.0),
    })
    .exec(&connection)
    .await
    .expect("a later version's sticker row lands");
    (dir, connection, repository, saved)
}

#[tokio::test]
async fn an_unknown_sticker_does_not_stop_the_entry() {
    let (_dir, _connection, repository, saved) = with_a_dragon_sticker().await;

    let found = repository
        .by_id(saved.id)
        .await
        .expect("the entry still reads")
        .expect("exists");

    assert_eq!(found.stickers, saved.stickers);
    assert_eq!(found.foreign_stickers.len(), 1);
    assert_eq!(found.foreign_stickers[0].kind, "dragonWave");
    assert_eq!(found.foreign_stickers[0].key, "dragon-1");
}

#[tokio::test]
async fn an_unknown_sticker_survives_a_save() {
    let (_dir, connection, repository, saved) = with_a_dragon_sticker().await;
    let found = repository
        .by_id(saved.id)
        .await
        .expect("reads")
        .expect("exists");

    repository
        .save(Entry {
            title: "Dragon day, edited".to_owned(),
            ..found
        })
        .await
        .expect("saves");

    let row = stickers::Entity::find_by_id("dragon-1".to_owned())
        .one(&connection)
        .await
        .expect("reads")
        .expect("the unknown sticker is still stored");
    assert_eq!(row.kind, "dragonWave");
    assert_eq!(row.entry_id, saved.id.to_text());
    assert!((row.x - 0.3).abs() < f32::EPSILON);
    assert!((row.size - 80.0).abs() < f32::EPSILON);
    assert!((row.rotation - 15.0).abs() < f32::EPSILON);
}

#[tokio::test]
async fn an_unknown_character_survives_a_save() {
    let (_dir, connection, repository) = repository().await;
    let saved = entry(26, "Fox day");
    repository.save(saved.clone()).await.expect("saves");
    entries::ActiveModel {
        id: ActiveValue::Unchanged(saved.id.to_text()),
        character: ActiveValue::Set(Some("fox".to_owned())),
        ..Default::default()
    }
    .update(&connection)
    .await
    .expect("a later version's character lands");
    let found = repository
        .by_id(saved.id)
        .await
        .expect("reads")
        .expect("exists");

    repository
        .save(Entry {
            title: "Fox day, edited".to_owned(),
            ..found
        })
        .await
        .expect("saves");

    let row = entries::Entity::find_by_id(saved.id.to_text())
        .one(&connection)
        .await
        .expect("reads")
        .expect("exists");
    assert_eq!(row.character.as_deref(), Some("fox"));
}

#[tokio::test]
async fn picking_a_character_replaces_an_unknown_one() {
    let (_dir, connection, repository) = repository().await;
    let saved = Entry {
        foreign_character: Some("fox".to_owned()),
        ..entry(27, "Fox day")
    };
    repository.save(saved.clone()).await.expect("saves");

    repository
        .save(Entry {
            character: Character::Cat,
            foreign_character: None,
            ..saved.clone()
        })
        .await
        .expect("saves");

    let row = entries::Entity::find_by_id(saved.id.to_text())
        .one(&connection)
        .await
        .expect("reads")
        .expect("exists");
    assert_eq!(row.character.as_deref(), Some("cat"));
}
