use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupTagsLiteQuery {
    pub name: String,
    pub page: i32,
    pub page_size: i32,
}
