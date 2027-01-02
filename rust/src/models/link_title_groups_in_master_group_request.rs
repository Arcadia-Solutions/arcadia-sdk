use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LinkTitleGroupsInMasterGroupRequest {
    pub other_title_group_id: i32,
    pub title_group_id: i32,
}
