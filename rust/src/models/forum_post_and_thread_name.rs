use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumPostAndThreadName {
    pub content: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub forum_thread_id: i64,
    pub forum_thread_name: String,
    pub id: i64,
    pub sticky: bool,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
