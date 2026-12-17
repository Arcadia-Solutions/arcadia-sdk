use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetUserRegistrationIp200Response {
    pub data: models::UserRegistrationIp,
    pub side_effects: Vec<models::SideEffect>,
}
