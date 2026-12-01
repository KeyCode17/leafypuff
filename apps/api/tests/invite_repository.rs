use api_testing::postgres::connect;
use chrono::{DateTime, Duration, Utc};
use leafypuff_api::domain::iam::{Invite, InviteOutcome, InviteRepository};
use leafypuff_api::infrastructure::iam::PgInviteRepository;
use uuid::Uuid;

fn unique_email() -> String {
    format!("{}@leafypuff.test", Uuid::new_v4().simple())
}

fn whole_seconds(at: DateTime<Utc>) -> DateTime<Utc> {
    DateTime::from_timestamp(at.timestamp(), 0).expect("a valid instant")
}

fn invite(email: &str, invited_at: DateTime<Utc>) -> Invite {
    Invite {
        email: email.to_owned(),
        invited_at,
        invited_by: None,
        used_at: None,
    }
}

#[tokio::test]
async fn test_list_two_invites_returns_newest_first() {
    let Some(connection) = connect().await else {
        return;
    };
    let repository = PgInviteRepository::new(connection);
    let older = unique_email();
    let newer = unique_email();
    let now = whole_seconds(Utc::now()) + Duration::days(3650);
    repository
        .add(invite(&older, now - Duration::minutes(5)))
        .await
        .expect("the older invite lands");
    repository
        .add(invite(&newer, now))
        .await
        .expect("the newer invite lands");

    let listed: Vec<String> = repository
        .list()
        .await
        .expect("the invites list")
        .into_iter()
        .map(|held| held.email)
        .filter(|email| *email == older || *email == newer)
        .collect();

    assert_eq!(listed, vec![newer, older]);
}

#[tokio::test]
async fn test_add_new_email_reports_created() {
    let Some(connection) = connect().await else {
        return;
    };
    let repository = PgInviteRepository::new(connection);
    let email = unique_email();
    let at = whole_seconds(Utc::now());

    let outcome = repository
        .add(invite(&email, at))
        .await
        .expect("the invite lands");

    assert_eq!(outcome, InviteOutcome::Created(invite(&email, at)));
}

#[tokio::test]
async fn test_add_existing_email_reports_existing_and_keeps_first_row() {
    let Some(connection) = connect().await else {
        return;
    };
    let repository = PgInviteRepository::new(connection);
    let email = unique_email();
    let first = whole_seconds(Utc::now());
    repository
        .add(invite(&email, first))
        .await
        .expect("the first invite lands");

    let again = repository
        .add(invite(&email, first + Duration::hours(1)))
        .await
        .expect("a second add is not an error");

    assert_eq!(again, InviteOutcome::Existing(invite(&email, first)));
}

#[tokio::test]
async fn test_mark_used_twice_keeps_first_use() {
    let Some(connection) = connect().await else {
        return;
    };
    let repository = PgInviteRepository::new(connection);
    let email = unique_email();
    let at = whole_seconds(Utc::now());
    repository
        .add(invite(&email, at))
        .await
        .expect("the invite lands");

    repository
        .mark_used(&email, at + Duration::minutes(1))
        .await
        .expect("the first use is recorded");
    repository
        .mark_used(&email, at + Duration::minutes(9))
        .await
        .expect("a second use is not an error");

    let found = repository
        .find(&email)
        .await
        .expect("the invite reads")
        .expect("the invite is there");
    assert_eq!(found.used_at, Some(at + Duration::minutes(1)));
}

#[tokio::test]
async fn test_remove_twice_reports_whether_it_existed() {
    let Some(connection) = connect().await else {
        return;
    };
    let repository = PgInviteRepository::new(connection);
    let email = unique_email();
    repository
        .add(invite(&email, Utc::now()))
        .await
        .expect("the invite lands");

    assert!(repository.remove(&email).await.expect("the first remove"));
    assert!(!repository.remove(&email).await.expect("the second remove"));
    assert!(repository.find(&email).await.expect("the read").is_none());
}
