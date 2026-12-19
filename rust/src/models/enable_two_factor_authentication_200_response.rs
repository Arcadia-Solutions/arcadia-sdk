use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EnableTwoFactorAuthentication200Response {
    pub data: models::EnabledTwoFactorAuthentication,
    pub side_effects: Vec<models::SideEffect>,
}
