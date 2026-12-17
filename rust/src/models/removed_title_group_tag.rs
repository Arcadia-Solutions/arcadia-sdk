use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RemovedTitleGroupTag {
    pub tag_name: String,
    pub title_group_id: i32,
}
