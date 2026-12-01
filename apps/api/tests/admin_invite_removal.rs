use api_testing::World;
use leafypuff_api::domain::admin::AdminError;
use leafypuff_api::domain::iam::{Account, AccountRepository, InviteAction};
use leafypuff_api::domain::rbac::{AuditAction, Permission};
use uuid::Uuid;

const FRIEND: &str = "friend@example.test";

fn action(actor_id: Uuid, email: &str) -> InviteAction {
    InviteAction {
        actor_id,
        email: email.to_owned(),
    }
}

async fn invited(world: &World) -> Uuid {
    let caller = world.operator(vec![Permission::InviteRead, Permission::InviteWrite]);
    world
        .admin
        .add_invite()
        .execute(action(caller, FRIEND))
        .await
        .expect("the invite is added");
    caller
}

fn audited(world: &World) -> Vec<AuditAction> {
    world
        .audit
        .snapshot()
        .into_iter()
        .map(|event| event.action)
        .collect()
}

#[tokio::test]
async fn test_remove_invite_listed_email_removes_and_audits_it() {
    let world = World::default();
    let caller = invited(&world).await;

    world
        .admin
        .remove_invite()
        .execute(action(caller, FRIEND))
        .await
        .expect("the invite is removed");

    assert!(world.invites.get(FRIEND).is_none());
    assert_eq!(
        audited(&world),
        vec![AuditAction::InviteAdded, AuditAction::InviteRemoved]
    );
}

#[tokio::test]
async fn test_remove_invite_missing_email_is_not_found() {
    let world = World::default();
    let caller = world.operator(vec![Permission::InviteWrite]);

    let refused = world
        .admin
        .remove_invite()
        .execute(action(caller, FRIEND))
        .await
        .expect_err("nothing to remove");

    assert!(matches!(refused, AdminError::InviteNotFound));
    assert!(audited(&world).is_empty());
}

#[tokio::test]
async fn test_remove_invite_used_email_keeps_its_account() {
    let world = World::default();
    let caller = invited(&world).await;
    world
        .accounts
        .insert(Account {
            id: Uuid::new_v4(),
            email: FRIEND.to_owned(),
            password_hash: "hashed:correct horse".to_owned(),
            display_name: None,
            email_verified_at: None,
            pending_email: None,
        })
        .await
        .expect("the account lands");

    world
        .admin
        .remove_invite()
        .execute(action(caller, FRIEND))
        .await
        .expect("the invite is removed");

    assert_eq!(world.accounts.snapshot().len(), 1);
}
