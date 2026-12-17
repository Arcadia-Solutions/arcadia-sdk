use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedTitleGroupComment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers_to_comment_id: Option<i64>,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refers_to_torrent_id: Option<i32>,
    pub title_group_id: i32,
}
