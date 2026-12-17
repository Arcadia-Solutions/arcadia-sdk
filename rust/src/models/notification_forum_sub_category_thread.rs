use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationForumSubCategoryThread {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub forum_sub_category_id: i32,
    pub forum_sub_category_name: String,
    pub forum_thread_id: i64,
    pub forum_thread_name: String,
    pub id: i64,
    pub read_status: bool,
}
