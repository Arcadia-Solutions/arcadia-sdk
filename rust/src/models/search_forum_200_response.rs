use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchForum200Response {
    pub data: models::PaginatedResultsForumSearchResult,
    pub side_effects: Vec<models::SideEffect>,
}
