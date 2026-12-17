use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsArtistSubscription {
    pub page: i32,
    pub page_size: i32,
    pub results: Vec<models::PaginatedResultsArtistSubscriptionResultsInner>,
    pub total_items: i64,
}
