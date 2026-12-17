use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SiteHighlight {
    pub alias: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub enabled: bool,
    pub forum_thread_id: i64,
    pub id: i32,
    pub item_id: i64,
    pub item_type: models::SiteHighlightItemType,
    pub position: i32,
}
