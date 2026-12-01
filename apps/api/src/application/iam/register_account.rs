use std::sync::Arc;

use tracing::instrument;
use uuid::Uuid;

use crate::domain::iam::{
    Account, AccountRepository, Clock, EmailSender, IamError, InviteRepository, OtpPurpose,
    PasswordHasher, email,
};

use super::issue_challenge::IssueChallenge;

pub struct RegisterInput {
    pub email: String,
    pub password: String,
    pub display_name: Option<String>,
}

pub struct RegisterAccount {
    accounts: Arc<dyn AccountRepository>,
    hasher: Arc<dyn PasswordHasher>,
    mail: Arc<dyn EmailSender>,
    challenge: IssueChallenge,
    invites: Arc<dyn InviteRepository>,
    clock: Arc<dyn Clock>,
    open: bool,
}

impl RegisterAccount {
    pub const fn new(
        accounts: Arc<dyn AccountRepository>,
        hasher: Arc<dyn PasswordHasher>,
        mail: Arc<dyn EmailSender>,
        challenge: IssueChallenge,
        invites: Arc<dyn InviteRepository>,
        clock: Arc<dyn Clock>,
        open: bool,
    ) -> Self {
        Self {
            accounts,
            hasher,
            mail,
            challenge,
            invites,
            clock,
            open,
        }
    }

    #[instrument(skip_all)]
    pub async fn execute(&self, input: RegisterInput) -> Result<(), IamError> {
        let address = email::normalise(&input.email);
        let invited = !self.open && self.invites.find(&address).await?.is_some();
        if !self.open && !invited {
            self.hasher.hash(&input.password)?;
            return Ok(());
        }

        let attempt = self
            .accounts
            .insert(Account {
                id: Uuid::new_v4(),
                email: address.clone(),
                password_hash: self.hasher.hash(&input.password)?,
                display_name: input.display_name,
                email_verified_at: None,
                pending_email: None,
            })
            .await;

        let stored = match attempt {
            Ok(account) => account,
            Err(IamError::EmailAlreadyRegistered) => {
                match self.awaiting_verification(&address).await? {
                    Some(account) => account,
                    None => return self.mail.send_existing_account_notice(&address).await,
                }
            }
            Err(error) => return Err(error),
        };

        if invited {
            self.invites.mark_used(&address, self.clock.now()).await?;
        }

        self.challenge
            .execute(stored.id, &address, OtpPurpose::VerifyEmail)
            .await
    }

    async fn awaiting_verification(&self, address: &str) -> Result<Option<Account>, IamError> {
        let account = self
            .accounts
            .by_email(address)
            .await?
            .ok_or(IamError::EmailAlreadyRegistered)?;
        if account.is_verified() {
            return Ok(None);
        }
        Ok(Some(account))
    }
}
