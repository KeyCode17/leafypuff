use leafypuff_api::application::iam::{
    CompleteSignIn, ConfirmEmailChange, RefreshSession, RegisterAccount, ResetPassword,
    StartEmailChange, StartPasswordReset, StartSignIn, VerifyEmail,
};

use crate::world::World;

impl World {
    pub fn register(&self) -> RegisterAccount {
        self.services.register()
    }

    pub fn verify_email(&self) -> VerifyEmail {
        self.services.verify_email()
    }

    pub fn start_sign_in(&self) -> StartSignIn {
        self.services.start_sign_in()
    }

    pub fn complete_sign_in(&self) -> CompleteSignIn {
        self.services.complete_sign_in()
    }

    pub fn start_password_reset(&self) -> StartPasswordReset {
        self.services.start_password_reset()
    }

    pub fn reset_password(&self) -> ResetPassword {
        self.services.reset_password()
    }

    pub fn start_email_change(&self) -> StartEmailChange {
        self.services.start_email_change()
    }

    pub fn confirm_email_change(&self) -> ConfirmEmailChange {
        self.services.confirm_email_change()
    }

    pub fn refresh(&self) -> RefreshSession {
        self.services.refresh()
    }
}
