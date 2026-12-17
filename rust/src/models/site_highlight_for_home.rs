use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SiteHighlightForHome {
    pub alias: String,
    pub forum_thread_id: i64,
    pub id: i32,
    pub item_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_image: Option<String>,
    pub item_type: models::SiteHighlightItemType,
    pub position: i32,
}
