use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetUserStats200Response {
    pub data: models::UserStatsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
