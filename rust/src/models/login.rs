use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Login {
    pub password: String,
    pub remember_me: bool,
    /// Required when the user enabled two factor authentication, ignored otherwise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_factor_authentication: Option<models::TwoFactorAuthenticationCode>,
    pub username: String,
}
