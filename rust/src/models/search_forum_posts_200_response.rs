use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchForumPosts200Response {
    pub data: models::PaginatedResultsForumPostWithLocation,
    pub side_effects: Vec<models::SideEffect>,
}
