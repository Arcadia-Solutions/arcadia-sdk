use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeleteEmptyTitleGroups200Response {
    pub data: models::DeleteEmptyTitleGroupsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
