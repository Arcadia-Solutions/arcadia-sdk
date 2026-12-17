use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedForumSubCategory {
    pub allowed_user_ids: Vec<i32>,
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_user_class_name: Option<String>,
    pub name: String,
    pub new_threads_restricted: bool,
    pub thread_sort_by: models::ForumThreadSortBy,
    pub thread_sort_direction: models::ForumThreadSortDirection,
}
