use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentActivitiesOverview {
    pub bonus_points_formula: String,
    pub bonus_points_per_day: i64,
    pub bonus_points_update_interval_seconds: i64,
}
