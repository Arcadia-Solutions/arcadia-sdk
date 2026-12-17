use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditForumCategory200Response {
    pub data: models::ForumCategory,
    pub side_effects: Vec<models::SideEffect>,
}
