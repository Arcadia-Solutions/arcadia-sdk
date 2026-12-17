use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumCategoryLite {
    pub id: i32,
    pub name: String,
}
