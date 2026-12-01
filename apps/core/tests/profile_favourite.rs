#![cfg(feature = "ffi")]

use leafypuff_core::domain::Character;
use leafypuff_core::ffi::LeafyPuffCore;

async fn core() -> (tempfile::TempDir, std::sync::Arc<LeafyPuffCore>) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir
        .path()
        .join("diary.sqlite")
        .to_string_lossy()
        .into_owned();
    let core = LeafyPuffCore::new(path).await.expect("the core opens");
    core.create_vault("a passphrase only this test uses".to_owned())
        .await
        .expect("the vault is created");
    (dir, core)
}

#[tokio::test]
async fn a_saved_favourite_reads_back() {
    let (_dir, core) = core().await;
    core.save_profile(Some("Wortel".to_owned()), None)
        .await
        .expect("the name saves");

    let saved = core
        .save_favourite_character(Character::Cat)
        .await
        .expect("the favourite saves");
    let read = core.profile().await.expect("the profile reads");

    assert_eq!(saved.favourite_character, Some(Character::Cat));
    assert_eq!(read.favourite_character, Some(Character::Cat));
    assert_eq!(read.display_name.as_deref(), Some("Wortel"));
    assert!(read.updated_at_ms > 0);
}

#[tokio::test]
async fn saving_the_name_keeps_the_favourite() {
    let (_dir, core) = core().await;
    core.save_favourite_character(Character::Turtle)
        .await
        .expect("the favourite saves");

    core.save_profile(Some("Wortel".to_owned()), None)
        .await
        .expect("the name saves");

    assert_eq!(
        core.profile().await.expect("reads").favourite_character,
        Some(Character::Turtle)
    );
}

#[tokio::test]
async fn a_new_profile_has_no_favourite() {
    let (_dir, core) = core().await;

    assert_eq!(
        core.profile().await.expect("reads").favourite_character,
        None
    );
}
