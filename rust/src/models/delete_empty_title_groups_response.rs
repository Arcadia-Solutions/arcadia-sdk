use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeleteEmptyTitleGroupsResponse {
    pub deleted_title_groups_amount: i64,
}
