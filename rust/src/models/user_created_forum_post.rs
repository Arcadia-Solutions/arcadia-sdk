use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedForumPost {
    pub content: String,
    pub forum_thread_id: i64,
}
