use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ActiveValue, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder,
    TryInsertResult,
};

use crate::domain::iam::{IamError, Invite, InviteOutcome, InviteRepository};

use super::entity::registration_invites;
use super::mapper;

const INVITE_MISSING: &str = "Invite missing after insert";
const INSERT_EMPTY: &str = "Invite insert carried no columns";

pub struct PgInviteRepository {
    connection: DatabaseConnection,
}

impl PgInviteRepository {
    pub const fn new(connection: DatabaseConnection) -> Self {
        Self { connection }
    }
}

fn invite(row: registration_invites::Model) -> Invite {
    Invite {
        email: row.email,
        invited_at: row.invited_at.with_timezone(&Utc),
        invited_by: row.invited_by,
        used_at: row.used_at.map(|at| at.with_timezone(&Utc)),
    }
}

#[async_trait]
impl InviteRepository for PgInviteRepository {
    async fn find(&self, email: &str) -> Result<Option<Invite>, IamError> {
        let row = registration_invites::Entity::find_by_id(email.to_owned())
            .one(&self.connection)
            .await
            .map_err(mapper::storage)?;
        Ok(row.map(invite))
    }

    async fn list(&self) -> Result<Vec<Invite>, IamError> {
        let rows = registration_invites::Entity::find()
            .order_by_desc(registration_invites::Column::InvitedAt)
            .all(&self.connection)
            .await
            .map_err(mapper::storage)?;
        Ok(rows.into_iter().map(invite).collect())
    }

    async fn add(&self, candidate: Invite) -> Result<InviteOutcome, IamError> {
        let email = candidate.email.clone();
        let attempt = registration_invites::Entity::insert(registration_invites::ActiveModel {
            email: ActiveValue::Set(candidate.email),
            invited_at: ActiveValue::Set(candidate.invited_at.fixed_offset()),
            invited_by: ActiveValue::Set(candidate.invited_by),
            used_at: ActiveValue::Set(candidate.used_at.map(|at| at.fixed_offset())),
        })
        .on_conflict(
            OnConflict::column(registration_invites::Column::Email)
                .do_nothing()
                .to_owned(),
        )
        .do_nothing()
        .exec(&self.connection)
        .await
        .map_err(mapper::storage)?;
        let stored = self
            .find(&email)
            .await?
            .ok_or_else(|| IamError::Storage(INVITE_MISSING.to_owned()))?;
        match attempt {
            TryInsertResult::Inserted(_) => Ok(InviteOutcome::Created(stored)),
            TryInsertResult::Conflicted => Ok(InviteOutcome::Existing(stored)),
            TryInsertResult::Empty => Err(IamError::Storage(INSERT_EMPTY.to_owned())),
        }
    }

    async fn remove(&self, email: &str) -> Result<bool, IamError> {
        let outcome = registration_invites::Entity::delete_by_id(email.to_owned())
            .exec(&self.connection)
            .await
            .map_err(mapper::storage)?;
        Ok(outcome.rows_affected > 0)
    }

    async fn mark_used(&self, email: &str, at: DateTime<Utc>) -> Result<(), IamError> {
        registration_invites::Entity::update_many()
            .col_expr(
                registration_invites::Column::UsedAt,
                at.fixed_offset().into(),
            )
            .filter(registration_invites::Column::Email.eq(email))
            .filter(registration_invites::Column::UsedAt.is_null())
            .exec(&self.connection)
            .await
            .map_err(mapper::storage)?;
        Ok(())
    }
}
