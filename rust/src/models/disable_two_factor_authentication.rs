use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DisableTwoFactorAuthentication {
    pub password: String,
    pub two_factor_authentication: models::TwoFactorAuthenticationCode,
}
