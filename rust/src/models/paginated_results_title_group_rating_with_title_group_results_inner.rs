use crate::models;
use serde::{Deserialize, Serialize};

/// A rating displayed outside of its title group.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsTitleGroupRatingWithTitleGroupResultsInner {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLite,
    pub id: i64,
    pub rating: i32,
    pub title_group: models::TitleGroupHierarchyLite,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
