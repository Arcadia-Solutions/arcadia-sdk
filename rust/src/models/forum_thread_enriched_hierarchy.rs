use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumThreadEnrichedHierarchy {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub forum_category_id: i32,
    pub forum_category_name: String,
    pub forum_sub_category_id: i32,
    pub forum_sub_category_name: String,
    pub id: i64,
    pub is_subscribed: bool,
    pub locked: bool,
    pub name: String,
    pub pinned: bool,
    pub posts_amount: i64,
    pub views_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<models::ForumPollHierarchy>,
}
