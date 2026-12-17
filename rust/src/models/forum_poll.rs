use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumPoll {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub forum_thread_id: i64,
    pub id: i64,
    pub question: String,
}
