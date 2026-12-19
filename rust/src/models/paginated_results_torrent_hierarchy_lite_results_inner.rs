use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsTorrentHierarchyLiteResultsInner {
    pub bonus_points_snatch_cost: i64,
    pub container: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<models::UserLite>,
    pub download_factor: i32,
    pub edition_group_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_text: Option<String>,
    pub extras: Vec<models::Extras>,
    pub features: Vec<models::Features>,
    pub grabbed: i64,
    pub id: i32,
    pub leechers: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_checksum: Option<models::LogChecksum>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_score: Option<i32>,
    pub media: models::TorrentMedia,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_status: Option<models::PeerStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_name: Option<String>,
    pub reports: Vec<models::TorrentReport>,
    pub seeders: i64,
    pub size: i64,
    pub staff_checked: bool,
    pub times_completed: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trumpable: Option<String>,
    pub upload_factor: i32,
    pub upload_method: String,
    /// `created_by` is only filled for the uploader themselves and for the users allowed to see the information hidden by the paranoia settings, this tells them the upload is anonymous.
    pub uploaded_as_anonymous: bool,
}
