use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsCollageSearchResultResultsInner {
    pub category: models::CollageCategory,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLite,
    pub created_by_id: i32,
    pub description: String,
    pub entries_amount: i64,
    pub id: i64,
    pub last_entry_at: chrono::DateTime<chrono::FixedOffset>,
    pub name: String,
    pub tags: Vec<String>,
}
