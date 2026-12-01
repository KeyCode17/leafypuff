#![cfg(feature = "ffi")]

use leafypuff_core::ffi::{
    FfiEntry, FfiForeignLettering, FfiForeignSticker, FfiLettering, FfiPhoto, FfiPlacedSticker,
    FfiStyleRun, LeafyPuffCore, LeafyPuffCoreError,
};

fn draft(id: &str) -> FfiEntry {
    FfiEntry {
        foreign_character: None,
        foreign_stickers: Vec::new(),
        character: leafypuff_core::domain::Character::Bunny,
        id: id.to_owned(),
        date: "2026-08-31".to_owned(),
        mood: leafypuff_core::domain::Mood::Loved,
        title: "Quiet morning".to_owned(),
        body: "Tea on the balcony.".to_owned(),
        tags: vec!["#slowday".to_owned(), "#tea".to_owned()],
        weather: Some(leafypuff_core::domain::Weather::Sunny),
        location: Some(leafypuff_core::domain::Location::Home),
        photos: vec![FfiPhoto {
            id: "photo-1".to_owned(),
            path: "/photos/one.jpg".to_owned(),
            ordinal: 0,
            taken_at: None,
        }],
        stickers: vec![FfiPlacedSticker {
            key: "sticker-1".to_owned(),
            sticker: leafypuff_core::domain::Sticker::BunSleep,
            x: 12.5,
            y: 48.25,
            size: 64.0,
            rotation: 90.0,
        }],
        letterings: Vec::new(),
        foreign_letterings: Vec::new(),
        created_at: "2026-08-31T08:00:00+00:00".to_owned(),
        updated_at: "2026-08-31T08:00:00+00:00".to_owned(),
    }
}

const VAULT_PASSPHRASE: &str = "a passphrase only this test uses";

async fn core() -> (tempfile::TempDir, std::sync::Arc<LeafyPuffCore>) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir
        .path()
        .join("diary.sqlite")
        .to_string_lossy()
        .into_owned();
    let core = LeafyPuffCore::new(path).await.expect("the core opens");
    core.create_vault(VAULT_PASSPHRASE.to_owned())
        .await
        .expect("the vault is created");
    (dir, core)
}

#[tokio::test]
async fn an_entry_survives_the_record_round_trip() {
    let (_dir, core) = core().await;
    let id = "11111111-1111-4111-8111-111111111111";

    let saved = core.save_entry(draft(id)).await.expect("saves");
    let read = core
        .entry_by_id(id.to_owned())
        .await
        .expect("reads")
        .expect("the entry exists");

    assert_eq!(read.id, saved.id);
    assert_eq!(read.date, "2026-08-31");
    assert_eq!(read.mood, leafypuff_core::domain::Mood::Loved);
    assert_eq!(read.title, "Quiet morning");
    assert_eq!(read.body, "Tea on the balcony.");
    assert_eq!(read.tags, vec!["#slowday".to_owned(), "#tea".to_owned()]);
    assert_eq!(read.weather, Some(leafypuff_core::domain::Weather::Sunny));
    assert_eq!(read.location, Some(leafypuff_core::domain::Location::Home));
    assert_eq!(read.photos, saved.photos);
    assert_eq!(read.stickers, saved.stickers);
}

#[tokio::test]
async fn missing_entry_maps_to_not_found() {
    let (_dir, core) = core().await;
    let absent = core
        .entry_by_id("22222222-2222-4222-8222-222222222222".to_owned())
        .await
        .expect("a missing entry is not an error for by_id");
    assert!(absent.is_none());

    let malformed = core.entry_by_id("not-a-uuid".to_owned()).await;
    assert!(matches!(malformed, Err(LeafyPuffCoreError::Invalid { .. })));

    let error = LeafyPuffCoreError::from(leafypuff_core::domain::CoreError::NotFound {
        id: "22222222-2222-4222-8222-222222222222".to_owned(),
    });
    assert!(matches!(error, LeafyPuffCoreError::NotFound { .. }));
}

fn ffi_header(end: u32) -> FfiLettering {
    FfiLettering {
        key: "head-1".to_owned(),
        text: "Friday".to_owned(),
        runs: vec![
            FfiStyleRun {
                start: 0,
                end: 3,
                font: "bungee".to_owned(),
                effect: "deep".to_owned(),
                color: 0xFF3A_434C,
                upper: true,
                extra_json: r#"{"sparkle":true}"#.to_owned(),
            },
            FfiStyleRun {
                start: 3,
                end,
                font: "pacifico".to_owned(),
                effect: "highlight".to_owned(),
                color: 0xFFC2_459B,
                upper: false,
                extra_json: String::new(),
            },
        ],
        frame: "sparkle".to_owned(),
        frame_color: 0xFFC2_459B,
        x: 0.25,
        y: 0.5,
        scale: 1.5,
        rotation: 8.0,
        extra_json: r#"{"glow":2}"#.to_owned(),
    }
}

#[test]
fn ffi_round_trip_keeps_foreign_items_and_extra_fields() {
    let foreign = r#"{"kind":"ink","strokes":[1,2]}"#.to_owned();
    let record = FfiEntry {
        letterings: vec![ffi_header(6)],
        foreign_letterings: vec![FfiForeignLettering {
            position: 1,
            json: foreign.clone(),
        }],
        ..draft("3f2a91c0-0000-4000-8000-0000000000e1")
    };

    let entry = leafypuff_core::domain::Entry::try_from(record).expect("a valid record");
    let back = FfiEntry::from(entry);

    assert_eq!(back.letterings.len(), 1);
    let header = &back.letterings[0];
    assert_eq!(header.runs.len(), 2);
    assert_eq!(header.runs[1].effect, "highlight");
    let run_extra: serde_json::Value =
        serde_json::from_str(&header.runs[0].extra_json).expect("json");
    assert_eq!(run_extra, serde_json::json!({"sparkle": true}));
    let extra: serde_json::Value = serde_json::from_str(&header.extra_json).expect("json");
    assert_eq!(extra, serde_json::json!({"glow": 2}));
    assert!((header.scale - 1.5).abs() < f64::EPSILON);
    assert_eq!(back.foreign_letterings.len(), 1);
    let crossed: serde_json::Value =
        serde_json::from_str(&back.foreign_letterings[0].json).expect("json");
    assert_eq!(
        crossed,
        serde_json::json!({"kind": "ink", "strokes": [1, 2]})
    );
}

#[test]
fn a_header_whose_runs_fall_short_is_repaired_not_refused() {
    let record = FfiEntry {
        letterings: vec![ffi_header(5)],
        ..draft("3f2a91c0-0000-4000-8000-0000000000e2")
    };

    let entry = leafypuff_core::domain::Entry::try_from(record).expect("the entry still saves");

    let leafypuff_core::domain::LetteringItem::Text(header) = &entry.letterings[0] else {
        unreachable!("a text header stays a text header");
    };
    assert!(header.validate().is_ok());
    assert_eq!(header.runs.last().map(|run| run.end), Some(6));
}

#[test]
fn a_scale_from_a_newer_client_is_kept() {
    let mut wide = ffi_header(6);
    wide.scale = 3.5;
    let record = FfiEntry {
        letterings: vec![wide],
        ..draft("3f2a91c0-0000-4000-8000-0000000000e3")
    };

    let entry = leafypuff_core::domain::Entry::try_from(record).expect("the entry still saves");

    let leafypuff_core::domain::LetteringItem::Text(header) = &entry.letterings[0] else {
        unreachable!("a text header stays a text header");
    };
    assert!((header.scale - 3.5).abs() < f64::EPSILON);
}

#[test]
fn foreign_items_keep_their_place() {
    let ink = serde_json::json!({"kind": "ink", "strokes": [1]});
    let text = leafypuff_core::domain::TextLettering::try_from(ffi_header(6)).expect("valid");
    let stored = leafypuff_core::domain::Entry {
        letterings: vec![
            leafypuff_core::domain::LetteringItem::Foreign(ink.clone()),
            leafypuff_core::domain::LetteringItem::Text(text),
            leafypuff_core::domain::LetteringItem::Foreign(ink),
        ],
        ..leafypuff_core::domain::Entry::try_from(draft("3f2a91c0-0000-4000-8000-0000000000e4"))
            .expect("valid")
    };

    let back =
        leafypuff_core::domain::Entry::try_from(FfiEntry::from(stored.clone())).expect("valid");

    assert_eq!(back.letterings, stored.letterings);
}

#[tokio::test]
async fn a_turtle_entry_crosses_the_ffi() {
    let (_dir, core) = core().await;
    let id = "11111111-1111-4111-8111-1111111111aa";

    core.save_entry(FfiEntry {
        character: leafypuff_core::domain::Character::Turtle,
        ..draft(id)
    })
    .await
    .expect("saves");

    let found = core
        .entry_by_id(id.to_owned())
        .await
        .expect("reads")
        .expect("the entry exists");
    assert_eq!(found.character, leafypuff_core::domain::Character::Turtle);
}

#[tokio::test]
async fn a_foreign_sticker_crosses_the_ffi_unchanged() {
    let (_dir, core) = core().await;
    let id = "11111111-1111-4111-8111-1111111111bb";
    let dragon = FfiForeignSticker {
        key: "dragon-1".to_owned(),
        kind: "dragonWave".to_owned(),
        x: 0.3,
        y: 0.7,
        size: 80.0,
        rotation: 15.0,
    };

    core.save_entry(FfiEntry {
        foreign_stickers: vec![dragon.clone()],
        ..draft(id)
    })
    .await
    .expect("saves");
    let first = core
        .entry_by_id(id.to_owned())
        .await
        .expect("reads")
        .expect("exists");
    core.save_entry(FfiEntry {
        title: "Edited".to_owned(),
        ..first
    })
    .await
    .expect("saves again");
    let second = core
        .entry_by_id(id.to_owned())
        .await
        .expect("reads")
        .expect("exists");

    assert_eq!(second.foreign_stickers, vec![dragon]);
    assert_eq!(second.stickers.len(), 1);
}
