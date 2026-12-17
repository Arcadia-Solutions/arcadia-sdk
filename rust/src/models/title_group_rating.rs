use serde::{Deserialize, Serialize};

/// A user's rating (percentage from 0 to 100) of a title group, optionally explained by a BBCode comment. A user has at most one per title group.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupRating {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub rating: i32,
    pub title_group_id: i32,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub user_id: i32,
}
