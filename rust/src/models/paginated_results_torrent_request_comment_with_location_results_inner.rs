use crate::models;
use serde::{Deserialize, Serialize};

/// A torrent request comment displayed outside of its torrent request: it carries the title group the request was made for.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsTorrentRequestCommentWithLocationResultsInner {
    pub content: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLiteAvatar,
    pub created_by_id: i32,
    pub id: i64,
    pub torrent_request_id: i64,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub title_group_id: i32,
    pub title_group_name: String,
}
