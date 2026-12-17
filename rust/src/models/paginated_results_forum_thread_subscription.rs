use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsForumThreadSubscription {
    pub page: i32,
    pub page_size: i32,
    pub results: Vec<models::PaginatedResultsForumThreadSubscriptionResultsInner>,
    pub total_items: i64,
}
