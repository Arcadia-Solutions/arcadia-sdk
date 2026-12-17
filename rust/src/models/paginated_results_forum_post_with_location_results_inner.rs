use crate::models;
use serde::{Deserialize, Serialize};

/// A forum post displayed outside of its thread: it carries the thread, sub category and category it was written in.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsForumPostWithLocationResultsInner {
    pub content: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLiteAvatar,
    pub forum_thread_id: i64,
    pub id: i64,
    pub locked: bool,
    /// Only filled when reading the posts of a thread; empty everywhere else.
    pub reactions: Vec<models::ContentReaction>,
    pub sticky: bool,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub category_id: i32,
    pub category_name: String,
    pub sub_category_id: i32,
    pub sub_category_name: String,
    pub thread_name: String,
}
