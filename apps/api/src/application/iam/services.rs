use std::sync::Arc;

use crate::domain::iam::{
    AccountRepository, Clock, EmailSender, InviteRepository, OtpGenerator, OtpRepository,
    PasswordHasher, RefreshTokenRepository, TokenIssuer, TokenVerifier,
};

use super::consume_challenge::ConsumeChallenge;
use super::issue_challenge::IssueChallenge;
use super::mint_session::MintSession;
use super::{
    CompleteSignIn, ConfirmEmailChange, ReadProfile, RefreshSession, RegisterAccount,
    ResetPassword, SaveProfile, StartEmailChange, StartPasswordReset, StartSignIn, VerifyEmail,
};

#[derive(Clone)]
pub struct IamServices {
    pub accounts: Arc<dyn AccountRepository>,
    pub credentials: Arc<dyn RefreshTokenRepository>,
    pub otps: Arc<dyn OtpRepository>,
    pub hasher: Arc<dyn PasswordHasher>,
    pub tokens: Arc<dyn TokenIssuer>,
    pub verifier: Arc<dyn TokenVerifier>,
    pub generator: Arc<dyn OtpGenerator>,
    pub mail: Arc<dyn EmailSender>,
    pub clock: Arc<dyn Clock>,
    pub invites: Arc<dyn InviteRepository>,
    pub registration_open: bool,
}

impl IamServices {
    pub fn read_profile(&self) -> ReadProfile {
        ReadProfile::new(Arc::clone(&self.accounts))
    }

    pub fn save_profile(&self) -> SaveProfile {
        SaveProfile::new(Arc::clone(&self.accounts))
    }

    pub fn register(&self) -> RegisterAccount {
        RegisterAccount::new(
            Arc::clone(&self.accounts),
            Arc::clone(&self.hasher),
            Arc::clone(&self.mail),
            self.issue_challenge(),
            Arc::clone(&self.invites),
            Arc::clone(&self.clock),
            self.registration_open,
        )
    }

    pub fn verify_email(&self) -> VerifyEmail {
        VerifyEmail::new(
            Arc::clone(&self.accounts),
            self.consume_challenge(),
            Arc::clone(&self.clock),
        )
    }

    pub fn start_sign_in(&self) -> StartSignIn {
        StartSignIn::new(
            Arc::clone(&self.accounts),
            Arc::clone(&self.hasher),
            self.issue_challenge(),
        )
    }

    pub fn complete_sign_in(&self) -> CompleteSignIn {
        CompleteSignIn::new(
            Arc::clone(&self.accounts),
            self.consume_challenge(),
            self.mint_session(),
        )
    }

    pub fn start_password_reset(&self) -> StartPasswordReset {
        StartPasswordReset::new(Arc::clone(&self.accounts), self.issue_challenge())
    }

    pub fn reset_password(&self) -> ResetPassword {
        ResetPassword::new(
            Arc::clone(&self.accounts),
            Arc::clone(&self.credentials),
            Arc::clone(&self.hasher),
            self.consume_challenge(),
            Arc::clone(&self.clock),
        )
    }

    pub fn start_email_change(&self) -> StartEmailChange {
        StartEmailChange::new(
            Arc::clone(&self.accounts),
            self.issue_challenge(),
            Arc::clone(&self.clock),
        )
    }

    pub fn confirm_email_change(&self) -> ConfirmEmailChange {
        ConfirmEmailChange::new(
            Arc::clone(&self.accounts),
            self.consume_challenge(),
            Arc::clone(&self.clock),
        )
    }

    pub fn refresh(&self) -> RefreshSession {
        RefreshSession::new(
            Arc::clone(&self.credentials),
            Arc::clone(&self.tokens),
            Arc::clone(&self.clock),
            self.mint_session(),
        )
    }

    fn issue_challenge(&self) -> IssueChallenge {
        IssueChallenge::new(
            Arc::clone(&self.otps),
            Arc::clone(&self.generator),
            Arc::clone(&self.mail),
            Arc::clone(&self.clock),
        )
    }

    fn consume_challenge(&self) -> ConsumeChallenge {
        ConsumeChallenge::new(
            Arc::clone(&self.otps),
            Arc::clone(&self.generator),
            Arc::clone(&self.clock),
        )
    }

    fn mint_session(&self) -> MintSession {
        MintSession::new(
            Arc::clone(&self.tokens),
            Arc::clone(&self.credentials),
            Arc::clone(&self.clock),
        )
    }
}
