use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsWikiSearchResultResultsInner {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub title: String,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
