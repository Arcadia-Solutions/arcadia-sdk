use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationTitleGroupComment {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub read_status: bool,
    /// exactly one of the comment and the rating is set
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_comment_id: Option<i64>,
    pub title_group_id: i32,
    pub title_group_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_rating_id: Option<i64>,
}
