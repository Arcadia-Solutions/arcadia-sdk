use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupCommentSearchQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    pub page: i32,
    pub page_size: i32,
}
