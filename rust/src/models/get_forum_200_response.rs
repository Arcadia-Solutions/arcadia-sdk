use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForum200Response {
    pub data: models::ForumOverview,
    pub side_effects: Vec<models::SideEffect>,
}
