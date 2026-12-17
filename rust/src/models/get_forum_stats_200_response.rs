use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumStats200Response {
    pub data: models::ForumStatsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
