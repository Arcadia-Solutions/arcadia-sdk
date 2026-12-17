use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsTitleGroupRatingHierarchy {
    pub page: i32,
    pub page_size: i32,
    pub results: Vec<models::PaginatedResultsTitleGroupRatingHierarchyResultsInner>,
    pub total_items: i64,
}
