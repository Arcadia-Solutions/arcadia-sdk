use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequest {
    /// only set for books
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_format: Option<models::BookFormat>,
    pub container: Vec<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_name: Option<String>,
    pub features: Vec<models::Features>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filled_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filled_by_torrent_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filled_by_user_id: Option<i32>,
    pub id: i64,
    pub media: models::TorrentRequestMedia,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_group: Option<String>,
    pub source: Vec<models::Source>,
    pub title_group_id: i32,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
