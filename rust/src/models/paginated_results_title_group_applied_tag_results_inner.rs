use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsTitleGroupAppliedTagResultsInner {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLite,
    pub tag_id: i32,
    pub tag_name: String,
    /// `tags` holds every tag applied to the title group, `edition_groups` is always empty
    pub title_group: models::TitleGroupHierarchyLite,
    /// amount of tags applied by `created_by` on any title group, within the requested time range
    pub user_applied_tags_amount: i64,
}
