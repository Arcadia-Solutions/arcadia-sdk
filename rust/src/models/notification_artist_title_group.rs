use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationArtistTitleGroup {
    pub artist_id: i64,
    pub artist_name: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub read_status: bool,
    pub title_group_id: i32,
    pub title_group_name: String,
}
