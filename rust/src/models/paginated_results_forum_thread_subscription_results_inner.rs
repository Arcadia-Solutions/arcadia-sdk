use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsForumThreadSubscriptionResultsInner {
    pub forum_sub_category_id: i32,
    pub id: i64,
    pub name: String,
    pub subscribed_at: chrono::DateTime<chrono::FixedOffset>,
}
