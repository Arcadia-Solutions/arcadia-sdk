use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReorderForumSubCategoryEntry {
    pub id: i32,
    pub sort_order: i32,
}
