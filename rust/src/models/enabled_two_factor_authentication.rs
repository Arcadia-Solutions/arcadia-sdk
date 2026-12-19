use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EnabledTwoFactorAuthentication {
    /// single use codes replacing the TOTP app when it is lost, only shown once
    pub recovery_codes: Vec<String>,
    /// tokens keeping the current session open, as every other session is closed
    pub tokens: models::LoginResponse,
}
