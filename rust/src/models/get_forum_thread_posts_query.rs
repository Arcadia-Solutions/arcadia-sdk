use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumThreadPostsQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i32>,
    pub page_size: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_id: Option<i64>,
    pub thread_id: i64,
}
