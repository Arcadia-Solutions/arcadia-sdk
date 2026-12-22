use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationHitAndRun {
    /// when it was confirmed, or will be if the torrent is not seeded again until then
    pub confirmation_at: chrono::DateTime<chrono::FixedOffset>,
    /// false when it is still pending
    pub confirmed: bool,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    /// in seconds
    pub missing_seed_time: i64,
    pub read_status: bool,
    pub title_group_id: i32,
    pub title_group_name: String,
    pub torrent_id: i32,
}
