use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsForumSearchResultResultsInner {
    pub category_id: i32,
    pub category_name: String,
    pub post: String,
    pub post_created_at: chrono::DateTime<chrono::FixedOffset>,
    pub post_created_by_id: i32,
    pub post_created_by_username: String,
    pub post_id: i64,
    pub sub_category_id: i32,
    pub sub_category_name: String,
    pub thread_id: i64,
    pub thread_name: String,
}
