use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchWikiArticles200Response {
    pub data: models::PaginatedResultsWikiSearchResult,
    pub side_effects: Vec<models::SideEffect>,
}
