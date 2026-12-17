use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupTags200Response {
    pub data: models::PaginatedResultsTitleGroupTagEnriched,
    pub side_effects: Vec<models::SideEffect>,
}
