use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumCategoryHierarchy {
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_user_class_name: Option<String>,
    pub name: String,
    pub sub_categories: Vec<models::ForumSubCategoryHierarchy>,
}
