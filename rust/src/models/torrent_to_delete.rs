use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentToDelete {
    pub deletion_reason: models::TorrentDeletionReason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_information: Option<String>,
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement_torrent_id: Option<i32>,
}
