use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetEmptyTitleGroups200Response {
    pub data: models::EmptyTitleGroupsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
