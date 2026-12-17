use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentActivity {
    pub bonus_points: i64,
    pub bonus_points_per_day: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub downloaded: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen_seeding_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grabbed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen_seeding_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub real_downloaded: i64,
    pub real_uploaded: i64,
    pub seeder: bool,
    pub torrent_id: i32,
    pub total_seed_time: i64,
    pub uploaded: i64,
    pub user_id: i32,
}
