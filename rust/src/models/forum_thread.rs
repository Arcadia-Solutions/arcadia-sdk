use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumThread {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub forum_sub_category_id: i32,
    pub id: i64,
    /// only stops new replies in the thread, its author can still edit it
    pub locked: bool,
    pub name: String,
    pub pinned: bool,
    pub posts_amount: i64,
    pub views_count: i64,
}
