use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedForumPoll {
    pub forum_thread_id: i64,
    pub options: Vec<String>,
    pub question: String,
}
