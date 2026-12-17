use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationAnnounceError {
    pub error_code: models::AnnounceErrorCode,
    pub first_seen_at: chrono::DateTime<chrono::FixedOffset>,
    /// hex encoded
    pub info_hash: String,
    pub last_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub occurrences: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_name: Option<String>,
    /// None when the info_hash is not known by the tracker
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_id: Option<i32>,
}
