use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetUser200Response {
    pub data: models::PublicProfile,
    pub side_effects: Vec<models::SideEffect>,
}
