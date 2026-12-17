use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AppliedTitleGroupTag {
    pub tag_id: i32,
    pub title_group_id: i32,
}
