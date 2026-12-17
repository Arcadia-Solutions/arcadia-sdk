use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumPollHierarchy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blank_votes_amount: Option<i64>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub has_voted: bool,
    pub id: i64,
    pub options: Vec<models::ForumPollOptionResult>,
    pub question: String,
}
