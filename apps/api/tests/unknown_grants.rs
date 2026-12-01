use api_testing::postgres::connect;
use leafypuff_api::domain::iam::{Account, AccountRepository};
use leafypuff_api::domain::rbac::{Permission, PermissionReader, RoleRepository};
use leafypuff_api::infrastructure::iam::PgAccountRepository;
use leafypuff_api::infrastructure::rbac::{PgPermissionReader, PgRoleRepository};
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement};
use uuid::Uuid;

const LATER_PERMISSION: &str = "feature:from_a_later_release";

async fn role_with_a_later_grant(connection: &DatabaseConnection) -> (Uuid, Uuid) {
    let holder = PgAccountRepository::new(connection.clone())
        .insert(Account {
            id: Uuid::new_v4(),
            email: format!("{}@leafypuff.test", Uuid::new_v4().simple()),
            password_hash: "$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA".to_owned(),
            display_name: None,
            email_verified_at: None,
            pending_email: None,
        })
        .await
        .expect("the account lands");
    let role_id = Uuid::new_v4();
    let statements = [
        "INSERT INTO roles (id, name, description) VALUES ($1, $2, NULL)",
        "INSERT INTO role_permissions (role_id, permission) VALUES ($1, 'audit:read')",
        "INSERT INTO role_permissions (role_id, permission) VALUES ($1, $2)",
    ];
    connection
        .execute(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            statements[0],
            [role_id.into(), role_id.simple().to_string().into()],
        ))
        .await
        .expect("the role inserts");
    connection
        .execute(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            statements[1],
            [role_id.into()],
        ))
        .await
        .expect("the known grant inserts");
    connection
        .execute(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            statements[2],
            [role_id.into(), LATER_PERMISSION.into()],
        ))
        .await
        .expect("the later grant inserts");
    PgRoleRepository::new(connection.clone())
        .assign(holder.id, role_id)
        .await
        .expect("the role is assigned");
    (holder.id, role_id)
}

#[tokio::test]
async fn test_granted_with_a_later_grant_keeps_the_known_ones() {
    let Some(connection) = connect().await else {
        return;
    };
    let (holder, _) = role_with_a_later_grant(&connection).await;

    let granted = PgPermissionReader::new(connection)
        .granted(holder)
        .await
        .expect("a grant from a later release must not fail the check");

    assert_eq!(granted, vec![Permission::AuditRead]);
}

#[tokio::test]
async fn test_role_listing_with_a_later_grant_keeps_the_known_ones() {
    let Some(connection) = connect().await else {
        return;
    };
    let (holder, role_id) = role_with_a_later_grant(&connection).await;

    let roles = PgRoleRepository::new(connection)
        .for_account(holder)
        .await
        .expect("a grant from a later release must not fail the listing");

    let role = roles
        .into_iter()
        .find(|held| held.id == role_id)
        .expect("the role is listed");
    assert_eq!(role.permissions, vec![Permission::AuditRead]);
}
