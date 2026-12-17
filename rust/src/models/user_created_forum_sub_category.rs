use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedForumSubCategory {
    pub allowed_user_ids: Vec<i32>,
    pub forum_category_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_user_class_name: Option<String>,
    pub name: String,
    pub new_threads_restricted: bool,
}
