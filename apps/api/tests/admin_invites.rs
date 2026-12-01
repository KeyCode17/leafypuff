use api_testing::World;
use leafypuff_api::domain::admin::AdminError;
use leafypuff_api::domain::iam::InviteAction;
use leafypuff_api::domain::rbac::{AuditAction, Permission};
use uuid::Uuid;

const FRIEND: &str = "friend@example.test";

fn owner(world: &World) -> Uuid {
    world.operator(vec![Permission::InviteRead, Permission::InviteWrite])
}

fn action(actor_id: Uuid, email: &str) -> InviteAction {
    InviteAction {
        actor_id,
        email: email.to_owned(),
    }
}

async fn listed(world: &World, caller: Uuid) -> Vec<String> {
    world
        .admin
        .list_invites()
        .execute(caller)
        .await
        .expect("the invites list")
        .into_iter()
        .map(|invite| invite.email)
        .collect()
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
async fn test_add_invite_new_email_lists_and_audits_it() {
    let world = World::default();
    let caller = owner(&world);

    let stored = world
        .admin
        .add_invite()
        .execute(action(caller, FRIEND))
        .await
        .expect("the invite is added");

    assert_eq!(stored.invited_by, Some(caller));
    assert!(stored.used_at.is_none());
    assert_eq!(listed(&world, caller).await, vec![FRIEND]);
    assert_eq!(audited(&world), vec![AuditAction::InviteAdded]);
    assert!(
        world
            .audit
            .snapshot()
            .iter()
            .all(|event| !event.detail.contains(FRIEND)),
        "an auditor must not read invited addresses"
    );
}

#[tokio::test]
async fn test_add_invite_padded_mixed_case_stores_normalised() {
    let world = World::default();
    let caller = owner(&world);

    world
        .admin
        .add_invite()
        .execute(action(caller, " Hanifah@Gmail.com "))
        .await
        .expect("the invite is added");

    assert_eq!(listed(&world, caller).await, vec!["hanifah@gmail.com"]);
}

#[tokio::test]
async fn test_add_invite_twice_keeps_one_row_and_one_audit_event() {
    let world = World::default();
    let caller = owner(&world);

    for raw in [FRIEND, "FRIEND@example.test"] {
        world
            .admin
            .add_invite()
            .execute(action(caller, raw))
            .await
            .expect("each add answers");
    }

    assert_eq!(listed(&world, caller).await.len(), 1);
    assert_eq!(audited(&world), vec![AuditAction::InviteAdded]);
}

#[tokio::test]
async fn test_add_invite_malformed_email_is_invalid() {
    let world = World::default();
    let caller = owner(&world);

    for raw in ["", "no-at", "a@", "@b", "a b@c", "a@b@c", "a\u{0}@b.c"] {
        let refused = world
            .admin
            .add_invite()
            .execute(action(caller, raw))
            .await
            .expect_err("a malformed address is refused");
        assert!(matches!(refused, AdminError::InvalidEmail), "{raw:?}");
    }
    assert!(listed(&world, caller).await.is_empty());
}

#[tokio::test]
async fn test_invites_without_permission_is_forbidden() {
    let world = World::default();
    let support = world.operator(vec![Permission::AccountList]);
    let reader = world.operator(vec![Permission::InviteRead]);

    let listing = world.admin.list_invites().execute(support).await;
    let adding = world
        .admin
        .add_invite()
        .execute(action(reader, FRIEND))
        .await;
    let removing = world
        .admin
        .remove_invite()
        .execute(action(reader, FRIEND))
        .await;

    assert!(matches!(listing, Err(AdminError::Forbidden)));
    assert!(matches!(adding, Err(AdminError::Forbidden)));
    assert!(matches!(removing, Err(AdminError::Forbidden)));
    assert!(world.invites.get(FRIEND).is_none());
}
