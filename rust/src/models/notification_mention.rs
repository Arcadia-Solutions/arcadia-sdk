use crate::models;
use serde::{Deserialize, Serialize};

/// An @username in a forum post or a comment
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationMention {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    /// exactly one of the forum post, title group comment and torrent request comment is set, along with its parent's id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forum_post_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forum_thread_id: Option<i64>,
    pub id: i64,
    pub mentioned_by: models::UserLite,
    /// the forum thread's name, or the title group's name for comments
    pub parent_name: String,
    pub read_status: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_comment_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_request_comment_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_request_id: Option<i64>,
}
