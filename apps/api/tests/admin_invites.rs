use api_testing::World;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use leafypuff_api::domain::iam::{Account, AccountRepository};
use leafypuff_api::domain::rbac::{AuditAction, Permission, Role};
use leafypuff_api::http::{AppState, build_router};
use leafypuff_api::infrastructure::DependencyProbe;
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const BODY_LIMIT: usize = 64 * 1024;
const INVITES: &str = "/v1/admin/invites";

fn router(world: &World) -> Router {
    let probe = DependencyProbe::new("postgres://unused".to_owned(), "127.0.0.1:3900".to_owned());
    build_router(AppState {
        readiness: probe,
        iam: world.services.clone(),
        sync: world.sync.clone(),
        media: world.media.clone(),
        rbac: world.rbac.clone(),
        admin: world.admin.clone(),
        catalog: world.catalog.clone(),
        privacy: world.privacy.clone(),
        release: world.release.clone(),
    })
}

fn operator(world: &World, permissions: Vec<Permission>) -> Uuid {
    let role = Role {
        id: Uuid::new_v4(),
        name: "operator".to_owned(),
        description: None,
        permissions,
    };
    let caller = Uuid::new_v4();
    world.roles.define(role.clone());
    world.roles.hold(caller, role.id);
    caller
}

fn owner(world: &World) -> Uuid {
    operator(world, vec![Permission::InviteRead, Permission::InviteWrite])
}

async fn send(app: Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.oneshot(request).await.expect("the router answers");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), BODY_LIMIT)
        .await
        .expect("the body reads");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn request(method: &str, path: &str, caller: Uuid, body: Option<Value>) -> Request<Body> {
    let builder = Request::builder()
        .method(method)
        .uri(path)
        .header("authorization", format!("Bearer access:{caller}"))
        .header("x-device-id", Uuid::new_v4().to_string());
    match body {
        Some(json) => builder
            .header("content-type", "application/json")
            .body(Body::from(json.to_string())),
        None => builder.body(Body::empty()),
    }
    .expect("the request builds")
}

async fn add(world: &World, caller: Uuid, email: &str) -> (StatusCode, Value) {
    send(
        router(world),
        request("POST", INVITES, caller, Some(json!({ "email": email }))),
    )
    .await
}

async fn listed(world: &World, caller: Uuid) -> Vec<String> {
    let (status, body) = send(router(world), request("GET", INVITES, caller, None)).await;
    assert_eq!(status, StatusCode::OK);
    body["data"]
        .as_array()
        .expect("the list is an array")
        .iter()
        .map(|row| row["email"].as_str().expect("an email").to_owned())
        .collect()
}

#[tokio::test]
async fn an_owner_adds_lists_and_removes_an_invite() {
    let world = World::default();
    let caller = owner(&world);

    let (status, body) = add(&world, caller, "friend@example.test").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["email"], "friend@example.test");
    assert!(body["data"]["used_at_ms"].is_null());
    assert_eq!(body["data"]["invited_by"], caller.to_string());
    assert_eq!(listed(&world, caller).await, vec!["friend@example.test"]);

    let (removed, _) = send(
        router(&world),
        request(
            "DELETE",
            &format!("{INVITES}/friend@example.test"),
            caller,
            None,
        ),
    )
    .await;
    assert_eq!(removed, StatusCode::OK);
    assert!(listed(&world, caller).await.is_empty());

    let actions: Vec<AuditAction> = world
        .audit
        .snapshot()
        .into_iter()
        .map(|event| event.action)
        .collect();
    assert_eq!(
        actions,
        vec![AuditAction::InviteAdded, AuditAction::InviteRemoved]
    );
}

#[tokio::test]
async fn an_added_email_is_stored_normalised() {
    let world = World::default();
    let caller = owner(&world);

    let (status, _) = add(&world, caller, " Hanifah@Gmail.com ").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed(&world, caller).await, vec!["hanifah@gmail.com"]);
}

#[tokio::test]
async fn adding_twice_keeps_one_row_and_one_audit_event() {
    let world = World::default();
    let caller = owner(&world);

    add(&world, caller, "friend@example.test").await;
    let (status, _) = add(&world, caller, "FRIEND@example.test").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed(&world, caller).await.len(), 1);
    assert_eq!(world.audit.snapshot().len(), 1);
}

#[tokio::test]
async fn a_malformed_email_is_refused_with_422() {
    let world = World::default();
    let caller = owner(&world);

    for raw in ["", "no-at", "a@", "@b", "a b@c", "a@b@c"] {
        let (status, _) = add(&world, caller, raw).await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{raw:?} was accepted"
        );
    }
    assert!(listed(&world, caller).await.is_empty());
}

#[tokio::test]
async fn removing_a_missing_invite_is_404() {
    let world = World::default();
    let caller = owner(&world);

    let (status, _) = send(
        router(&world),
        request(
            "DELETE",
            &format!("{INVITES}/nobody@example.test"),
            caller,
            None,
        ),
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(world.audit.snapshot().is_empty());
}

#[tokio::test]
async fn removing_an_invite_leaves_the_account_it_created() {
    let world = World::default();
    let caller = owner(&world);
    add(&world, caller, "friend@example.test").await;
    world
        .accounts
        .insert(Account {
            id: Uuid::new_v4(),
            email: "friend@example.test".to_owned(),
            password_hash: "hashed:x".to_owned(),
            display_name: None,
            email_verified_at: None,
            pending_email: None,
        })
        .await
        .expect("the account lands");

    send(
        router(&world),
        request(
            "DELETE",
            &format!("{INVITES}/friend@example.test"),
            caller,
            None,
        ),
    )
    .await;

    assert_eq!(world.accounts.snapshot().len(), 1);
}

#[tokio::test]
async fn a_caller_without_invite_permissions_is_forbidden() {
    let world = World::default();
    let support = operator(
        &world,
        vec![Permission::AccountList, Permission::AccountRead],
    );
    let reader = operator(&world, vec![Permission::InviteRead]);

    let (listing, _) = send(router(&world), request("GET", INVITES, support, None)).await;
    let (adding, _) = add(&world, reader, "friend@example.test").await;

    assert_eq!(listing, StatusCode::FORBIDDEN);
    assert_eq!(adding, StatusCode::FORBIDDEN);
    assert!(world.invites.get("friend@example.test").is_none());
}
