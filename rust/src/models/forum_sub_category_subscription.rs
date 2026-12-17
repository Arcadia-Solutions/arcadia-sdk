use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumSubCategorySubscription {
    pub id: i32,
    pub name: String,
    pub subscribed_at: chrono::DateTime<chrono::FixedOffset>,
}
