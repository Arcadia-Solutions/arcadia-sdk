use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentStatsDataPoint {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute_value: Option<String>,
    /// uploads
    pub count: i64,
    pub period: chrono::DateTime<chrono::FixedOffset>,
    /// sum of the sizes of the snatched torrents
    pub snatched_size: i64,
    pub snatches: i64,
    pub total_size: i64,
}
