use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumThread200Response {
    pub data: models::ForumThreadEnrichedHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
