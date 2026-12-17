use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CheckMissingRegistrationIps200Response {
    pub data: models::CheckMissingRegistrationIpsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
