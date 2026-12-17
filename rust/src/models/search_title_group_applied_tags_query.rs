use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupAppliedTagsQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<models::ContentType>,
    /// when true, only the tags applied by a user who did not create the title group are returned
    pub exclude_title_group_creator: bool,
    pub order_by_column: models::TitleGroupAppliedTagOrderByColumn,
    pub order_by_direction: models::OrderByDirection,
    pub page: i32,
    pub page_size: i32,
    /// exact name of the tag
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_name: Option<String>,
    /// partial name of the title group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_name: Option<String>,
    /// start of the time range used to compute `user_applied_tags_amount`, does not filter the results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_applied_tags_after: Option<chrono::DateTime<chrono::FixedOffset>>,
    /// end of the time range used to compute `user_applied_tags_amount`, does not filter the results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_applied_tags_before: Option<chrono::DateTime<chrono::FixedOffset>>,
    /// partial username of the user who applied the tag
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}
