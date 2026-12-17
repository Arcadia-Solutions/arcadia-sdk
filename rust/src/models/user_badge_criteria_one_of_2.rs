use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserBadgeCriteriaOneOf2 {
    pub minimum_thread_amount: i32,
    pub minimum_thread_name_character_count: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_substring: Option<String>,
    pub r#type: Type,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Type {
    #[default]
    #[serde(rename = "forum_threads")]
    ForumThreads,
}
