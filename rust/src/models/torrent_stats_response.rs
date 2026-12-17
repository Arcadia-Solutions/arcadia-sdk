use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentStatsResponse {
    pub data: Vec<models::TorrentStatsDataPoint>,
    pub deletions: Vec<models::TorrentDeletionsStatsDataPoint>,
    pub title_groups_per_release_year: Vec<models::TitleGroupsPerReleaseYearDataPoint>,
    /// site wide, regardless of the selected period
    pub total_seeding_size: i64,
    pub unique_uploaders: i64,
}
