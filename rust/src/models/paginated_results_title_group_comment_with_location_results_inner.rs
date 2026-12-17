use crate::models;
use serde::{Deserialize, Serialize};

/// A title group comment displayed outside of its title group: it carries the title group it was written on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsTitleGroupCommentWithLocationResultsInner {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers_to_comment_id: Option<i64>,
    /// the rating the author gave to the title group, if they rated it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_rating: Option<i32>,
    pub content: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLiteAvatar,
    pub created_by_id: i32,
    pub id: i64,
    pub locked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refers_to_torrent_id: Option<i32>,
    pub title_group_id: i32,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub title_group_name: String,
}
