use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditForumSubCategory200Response {
    pub data: models::ForumSubCategory,
    pub side_effects: Vec<models::SideEffect>,
}
