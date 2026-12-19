use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentHierarchy {
    pub bonus_points_snatch_cost: i64,
    pub container: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<models::UserLite>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub download_factor: i32,
    pub edition_group_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_text: Option<String>,
    pub extras: Vec<models::Extras>,
    pub features: Vec<models::Features>,
    pub file_amount_per_type: std::collections::HashMap<String, i32>,
    pub file_list: models::TorrentFileList,
    pub grabbed: i64,
    pub id: i32,
    /// Last time a peer was seen seeding this torrent. Only set when it has no seeders left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seeded_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub leechers: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_checksum: Option<models::LogChecksum>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_deductions: Option<Vec<models::LogDeduction>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_score: Option<i32>,
    pub logs: Vec<String>,
    pub media: models::TorrentMedia,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mediainfo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_status: Option<models::PeerStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_name: Option<String>,
    pub reports: Vec<models::TorrentReport>,
    /// When the current user last sent a reseed request for this torrent, if one is still outstanding. Only set when the torrent has no seeders left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reseed_request_sent_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub seeders: i64,
    pub size: i64,
    pub staff_checked: bool,
    pub times_completed: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trumpable: Option<String>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub upload_factor: i32,
    pub upload_method: String,
    pub uploaded_as_anonymous: bool,
}
