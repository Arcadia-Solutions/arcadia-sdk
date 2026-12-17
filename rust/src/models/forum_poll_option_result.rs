use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumPollOptionResult {
    pub content: String,
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub votes_amount: Option<i64>,
}
