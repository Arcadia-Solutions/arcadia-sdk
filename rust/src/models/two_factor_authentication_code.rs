use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TwoFactorAuthenticationCode {
    /// current code of the TOTP app, or one of the recovery codes
    pub code: String,
    pub is_recovery_code: bool,
}
