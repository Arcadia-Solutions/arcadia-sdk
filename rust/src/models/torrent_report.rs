use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentReport {
    pub description: String,
    pub id: i64,
    pub reported_at: chrono::DateTime<chrono::FixedOffset>,
    pub reported_by: models::UserLite,
    pub reported_torrent_id: i32,
}
