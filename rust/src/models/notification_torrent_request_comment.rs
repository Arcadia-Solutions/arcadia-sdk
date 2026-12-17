use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationTorrentRequestComment {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub read_status: bool,
    pub title_group_name: String,
    pub torrent_request_comment_id: i64,
    pub torrent_request_id: i64,
}
