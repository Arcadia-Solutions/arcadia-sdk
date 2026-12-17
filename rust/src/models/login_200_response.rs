use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Login200Response {
    pub data: models::LoginResponse,
    pub side_effects: Vec<models::SideEffect>,
}
