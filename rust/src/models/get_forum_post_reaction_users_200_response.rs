use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumPostReactionUsers200Response {
    pub data: Vec<models::ForumPostReactionUsers>,
    pub side_effects: Vec<models::SideEffect>,
}
