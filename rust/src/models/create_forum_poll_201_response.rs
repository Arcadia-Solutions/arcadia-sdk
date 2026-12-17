use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateForumPoll201Response {
    pub data: models::ForumPoll,
    pub side_effects: Vec<models::SideEffect>,
}
