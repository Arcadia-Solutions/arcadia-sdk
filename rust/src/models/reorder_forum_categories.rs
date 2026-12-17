use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReorderForumCategories {
    pub categories: Vec<models::ReorderForumCategoryEntry>,
}
