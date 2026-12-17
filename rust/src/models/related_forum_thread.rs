use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RelatedForumThread {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub forum_thread_id: i64,
    pub thread_name: String,
}
