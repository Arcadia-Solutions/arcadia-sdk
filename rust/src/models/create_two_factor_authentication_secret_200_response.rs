use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateTwoFactorAuthenticationSecret200Response {
    pub data: models::TwoFactorAuthenticationSecret,
    pub side_effects: Vec<models::SideEffect>,
}
