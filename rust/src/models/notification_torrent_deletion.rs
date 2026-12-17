use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationTorrentDeletion {
    pub deleted_at: chrono::DateTime<chrono::FixedOffset>,
    pub deletion_reason: models::TorrentDeletionReason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_information: Option<String>,
    pub read_status: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement_torrent_id: Option<i32>,
    pub title_group_name: String,
    pub torrent_id: i32,
}
