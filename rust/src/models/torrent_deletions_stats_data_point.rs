use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentDeletionsStatsDataPoint {
    pub count: i64,
    pub duplicate: i64,
    pub other: i64,
    pub period: chrono::DateTime<chrono::FixedOffset>,
    pub trumped: i64,
}
