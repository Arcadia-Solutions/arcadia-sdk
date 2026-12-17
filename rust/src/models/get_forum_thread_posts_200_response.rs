use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumThreadPosts200Response {
    pub data: models::PaginatedResultsForumPostHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
