use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumThreadPostLite {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLite,
    pub id: i64,
    pub name: String,
    pub thread_id: i64,
}
