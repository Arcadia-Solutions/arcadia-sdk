use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumSubCategoryHierarchy {
    /// only filled for users who can edit the sub category
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_users: Option<Vec<models::UserLite>>,
    pub category: models::ForumCategoryLite,
    pub id: i32,
    pub is_allowed_poster: bool,
    pub is_subscribed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_post_in_thread: Option<models::ForumThreadPostLite>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_user_class_name: Option<String>,
    pub name: String,
    pub new_threads_restricted: bool,
    pub posts_amount: i64,
    pub thread_sort_by: models::ForumThreadSortBy,
    pub thread_sort_direction: models::ForumThreadSortDirection,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threads: Option<Vec<models::ForumThreadHierarchy>>,
    pub threads_amount: i64,
}
