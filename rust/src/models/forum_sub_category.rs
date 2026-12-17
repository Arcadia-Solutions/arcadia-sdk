use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumSubCategory {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub forum_category_id: i32,
    pub id: i32,
    /// only users of this class or of a class promoted from it see the sub category, every class when null
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_user_class_name: Option<String>,
    pub name: String,
    pub new_threads_restricted: bool,
    pub posts_amount: i64,
    pub sort_order: i32,
    pub thread_sort_by: models::ForumThreadSortBy,
    pub thread_sort_direction: models::ForumThreadSortDirection,
    pub threads_amount: i64,
}
