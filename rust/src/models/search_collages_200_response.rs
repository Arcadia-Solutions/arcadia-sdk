use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchCollages200Response {
    pub data: models::PaginatedResultsCollageSearchResult,
    pub side_effects: Vec<models::SideEffect>,
}
