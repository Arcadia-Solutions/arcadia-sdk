use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeleteEmptyTitleGroupsRequest {
    /// Only delete title groups created at or after this date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_after: Option<chrono::DateTime<chrono::FixedOffset>>,
    /// Only delete title groups created strictly before this date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_before: Option<chrono::DateTime<chrono::FixedOffset>>,
    /// Only delete these title groups among the empty ones, all of them if not given
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_ids: Option<Vec<i32>>,
}
