use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupComments200Response {
    pub data: models::PaginatedResultsTitleGroupCommentSearchResult,
    pub side_effects: Vec<models::SideEffect>,
}
