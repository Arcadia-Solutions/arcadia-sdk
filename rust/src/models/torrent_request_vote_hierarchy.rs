use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestVoteHierarchy {
    pub bounty_bonus_points: i64,
    pub bounty_upload: i64,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLite,
    pub created_by_id: i32,
    pub id: i64,
    pub torrent_request_id: i64,
}
