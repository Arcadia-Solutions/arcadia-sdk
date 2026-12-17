use crate::models;
use serde::{Deserialize, Serialize};

/// Aggregates over every title group of a single catalog, be it an artist, a series or a collage, without any period filter: unlike the torrent stats, these describe the catalog of that entry rather than its upload activity.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupStatsResponse {
    pub content_types: Vec<models::TitleGroupAttributeCountDataPoint>,
    pub title_groups_per_release_year: Vec<models::TitleGroupsPerReleaseYearDataPoint>,
}
