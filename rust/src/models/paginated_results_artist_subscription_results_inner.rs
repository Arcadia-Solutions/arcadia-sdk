use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsArtistSubscriptionResultsInner {
    pub aliases: Vec<String>,
    pub id: i64,
    pub name: String,
    pub pictures: Vec<String>,
    pub subscribed_at: chrono::DateTime<chrono::FixedOffset>,
}
