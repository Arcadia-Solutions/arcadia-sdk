use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumThreadHierarchy {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLite,
    pub ever_opened: bool,
    pub has_new_posts: bool,
    pub id: i64,
    pub latest_post: models::ForumThreadPostLite,
    pub locked: bool,
    pub name: String,
    pub pinned: bool,
    pub posts_amount: i64,
    pub views_count: i64,
}
