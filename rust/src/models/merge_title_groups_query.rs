use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MergeTitleGroupsQuery {
    pub source_title_group_id: i32,
    pub target_title_group_id: i32,
}
