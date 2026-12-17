use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsArtistSearchResultResultsInner {
    pub aliases: Vec<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub id: i64,
    pub name: String,
    pub pictures: Vec<String>,
    pub title_groups_amount: i32,
}
