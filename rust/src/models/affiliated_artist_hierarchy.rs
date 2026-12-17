use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AffiliatedArtistHierarchy {
    pub artist: models::Artist,
    pub artist_id: i64,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    pub roles: Vec<models::ArtistRole>,
    pub title_group_id: i32,
}
