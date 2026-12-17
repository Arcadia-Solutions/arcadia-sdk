use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CollageEnriched {
    pub collage: models::Collage,
    pub is_subscribed: bool,
    pub title_group_stats: models::TitleGroupStatsResponse,
}
