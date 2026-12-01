use std::sync::Arc;

use tracing::{instrument, warn};
use uuid::Uuid;

use crate::domain::iam::{
    Account, AccountRepository, Clock, EmailSender, IamError, InviteRepository, OtpPurpose,
    PasswordHasher, email,
};

use super::issue_challenge::IssueChallenge;

const UNFINISHED_INVITED_REGISTRATION: &str = "An invited registration did not finish";

enum Admission {
    Open,
    Invited,
}

struct Applicant {
    address: String,
    password_hash: String,
    display_name: Option<String>,
}

pub struct RegisterInput {
    pub email: String,
    pub password: String,
    pub display_name: Option<String>,
}

#[derive(Clone)]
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
        let password_hash = self.hasher.hash(&input.password)?;
        let applicant = Applicant {
            address,
            password_hash,
            display_name: input.display_name,
        };
        if self.open {
            return self.enrol(applicant, Admission::Open).await;
        }
        if self.invites.find(&applicant.address).await?.is_none() {
            return Ok(());
        }
        let worker = self.clone();
        tokio::spawn(async move {
            if let Err(error) = worker.enrol(applicant, Admission::Invited).await {
                warn!(%error, "{UNFINISHED_INVITED_REGISTRATION}");
            }
        });
        Ok(())
    }

    async fn enrol(&self, applicant: Applicant, admission: Admission) -> Result<(), IamError> {
        let attempt = self
            .accounts
            .insert(Account {
                id: Uuid::new_v4(),
                email: applicant.address.clone(),
                password_hash: applicant.password_hash,
                display_name: applicant.display_name,
                email_verified_at: None,
                pending_email: None,
            })
            .await;

        let stored = match attempt {
            Ok(account) => account,
            Err(IamError::EmailAlreadyRegistered) => {
                match self.awaiting_verification(&applicant.address).await? {
                    Some(account) => account,
                    None => {
                        return self
                            .mail
                            .send_existing_account_notice(&applicant.address)
                            .await;
                    }
                }
            }
            Err(error) => return Err(error),
        };

        if let Admission::Invited = admission {
            self.invites
                .mark_used(&applicant.address, self.clock.now())
                .await?;
        }

        self.challenge
            .execute(stored.id, &applicant.address, OtpPurpose::VerifyEmail)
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
