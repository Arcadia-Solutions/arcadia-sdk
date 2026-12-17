use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestCommentHierarchy {
    pub content: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLiteAvatar,
    pub created_by_id: i32,
    pub id: i64,
    pub torrent_request_id: i64,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
