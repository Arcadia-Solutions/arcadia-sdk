use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserStatsDataPoint {
    pub count: i64,
    pub period: chrono::DateTime<chrono::FixedOffset>,
}
