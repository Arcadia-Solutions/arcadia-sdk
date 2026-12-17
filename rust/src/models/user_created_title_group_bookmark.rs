use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedTitleGroupBookmark {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub title_group_id: i32,
}
