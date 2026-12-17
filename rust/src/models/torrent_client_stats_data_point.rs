use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentClientStatsDataPoint {
    pub client: String,
    pub count: i64,
}
