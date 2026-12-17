use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateApiKey201Response {
    pub data: models::CreatedApiKey,
    pub side_effects: Vec<models::SideEffect>,
}
