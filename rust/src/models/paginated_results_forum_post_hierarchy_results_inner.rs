use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsForumPostHierarchyResultsInner {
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
}
