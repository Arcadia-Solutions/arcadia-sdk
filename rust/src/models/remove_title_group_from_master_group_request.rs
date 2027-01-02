use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RemoveTitleGroupFromMasterGroupRequest {
    pub title_group_id: i32,
}
