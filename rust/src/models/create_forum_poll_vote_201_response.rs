use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateForumPollVote201Response {
    pub data: models::ForumPollHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
