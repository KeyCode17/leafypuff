use api_testing::World;
use leafypuff_api::application::iam::RegisterInput;
use leafypuff_api::domain::iam::{Clock, Invite, email};

const INVITEE: &str = "Invitee@Example.test";
const INVITEE_NORMALISED: &str = "invitee@example.test";
const PASSWORD: &str = "correct horse battery";

fn closed_world() -> World {
    let mut world = World::default();
    world.services.registration_open = false;
    world
}

fn invite(world: &World, raw: &str) {
    world.invites.put(Invite {
        email: email::normalise(raw),
        invited_at: world.clock.now(),
        invited_by: None,
        used_at: None,
    });
}

fn signup() -> RegisterInput {
    RegisterInput {
        email: INVITEE.to_owned(),
        password: PASSWORD.to_owned(),
        display_name: None,
    }
}

#[tokio::test]
async fn test_register_closed_invited_address_creates_account_and_marks_invite_used() {
    let world = closed_world();
    invite(&world, INVITEE_NORMALISED);
    world.generator.queue("123456");

    world
        .register()
        .execute(signup())
        .await
        .expect("an invited address registers");

    assert_eq!(world.accounts.snapshot().len(), 1);
    assert_eq!(world.mailer.sent().len(), 1);
    let held = world
        .invites
        .get(INVITEE_NORMALISED)
        .expect("the invite stays");
    assert_eq!(held.used_at, Some(world.clock.now()));
}

#[tokio::test]
async fn test_register_closed_invite_in_other_case_still_matches() {
    let world = closed_world();
    invite(&world, " INVITEE@example.TEST ");
    world.generator.queue("123456");

    world
        .register()
        .execute(signup())
        .await
        .expect("an invited address registers");

    assert_eq!(world.accounts.snapshot().len(), 1);
}

#[tokio::test]
async fn test_register_closed_uninvited_address_pays_a_hash_and_stores_nothing() {
    let world = closed_world();
    invite(&world, "someone-else@example.test");

    world
        .register()
        .execute(signup())
        .await
        .expect("an uninvited address is answered like any other");

    assert_eq!(world.hasher.hashes(), 1);
    assert!(world.accounts.snapshot().is_empty());
    assert!(world.mailer.sent().is_empty());
    assert!(world.mailer.notices().is_empty());
}

#[tokio::test]
async fn test_register_closed_invited_unverified_twice_mails_a_fresh_code() {
    let world = closed_world();
    invite(&world, INVITEE_NORMALISED);
    world.generator.queue("123456");
    world.generator.queue("654321");

    for _ in 0..2 {
        world
            .register()
            .execute(signup())
            .await
            .expect("an invited address registers");
    }

    assert_eq!(world.accounts.snapshot().len(), 1);
    assert_eq!(world.mailer.sent().len(), 2);
}
