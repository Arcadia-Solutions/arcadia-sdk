use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedForumPollVote {
    pub forum_poll_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forum_poll_option_id: Option<i64>,
}
