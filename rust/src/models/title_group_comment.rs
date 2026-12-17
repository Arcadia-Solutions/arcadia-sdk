use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupComment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers_to_comment_id: Option<i64>,
    pub content: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub id: i64,
    pub locked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refers_to_torrent_id: Option<i32>,
    pub title_group_id: i32,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
