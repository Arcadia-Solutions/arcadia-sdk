use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ArtistEnriched {
    pub artist: models::Artist,
    pub is_subscribed_to_title_groups: bool,
    pub related_threads: Vec<models::RelatedForumThread>,
    pub tags: std::collections::HashMap<String, i64>,
    pub title_group_stats: models::TitleGroupStatsResponse,
}
