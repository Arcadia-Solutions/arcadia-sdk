use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SeriesEnriched {
    pub related_threads: Vec<models::RelatedForumThread>,
    pub series: models::Series,
    pub tags: std::collections::HashMap<String, i64>,
    pub title_group_stats: models::TitleGroupStatsResponse,
}
