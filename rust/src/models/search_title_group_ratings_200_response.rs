use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupRatings200Response {
    pub data: models::PaginatedResultsTitleGroupRatingHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
