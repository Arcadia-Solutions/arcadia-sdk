use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumSubCategoryThreads200Response {
    pub data: models::ForumSubCategoryHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
