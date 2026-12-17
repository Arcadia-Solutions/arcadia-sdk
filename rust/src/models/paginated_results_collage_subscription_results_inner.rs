use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsCollageSubscriptionResultsInner {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    pub id: i64,
    pub name: String,
    pub subscribed_at: chrono::DateTime<chrono::FixedOffset>,
}
