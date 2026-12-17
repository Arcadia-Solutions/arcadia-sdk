use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateForumThread200Response {
    pub data: models::ForumThread,
    pub side_effects: Vec<models::SideEffect>,
}
