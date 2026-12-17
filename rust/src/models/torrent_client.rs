use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentClient {
    pub agent: String,
    pub first_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub ip: String,
    pub last_seen_at: chrono::DateTime<chrono::FixedOffset>,
    pub port: i32,
    pub real_downloaded: i64,
    pub real_uploaded: i64,
}
