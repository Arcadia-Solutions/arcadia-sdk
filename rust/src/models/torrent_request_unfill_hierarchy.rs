use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestUnfillHierarchy {
    pub filled_at: chrono::DateTime<chrono::FixedOffset>,
    pub filled_by_torrent_id: i32,
    pub filled_by_user: models::UserLite,
    pub id: i64,
    pub reason: String,
    pub unfilled_at: chrono::DateTime<chrono::FixedOffset>,
    pub unfilled_by: models::UserLite,
}
