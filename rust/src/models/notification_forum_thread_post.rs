use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationForumThreadPost {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub forum_post_id: i64,
    pub forum_thread_id: i64,
    pub forum_thread_name: String,
    pub id: i64,
    pub read_status: bool,
}
