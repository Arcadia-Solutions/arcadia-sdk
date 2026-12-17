use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationReseedRequest {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    /// True once the recipient has marked every request for this torrent as read.
    pub read_status: bool,
    /// Every user who has requested a reseed for this torrent (one line per torrent).
    pub requested_by: Vec<models::UserLite>,
    pub title_group_id: i32,
    pub title_group_name: String,
    pub torrent_id: i32,
}
