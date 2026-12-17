use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReorderForumSubCategories {
    pub forum_category_id: i32,
    pub sub_categories: Vec<models::ReorderForumSubCategoryEntry>,
}
