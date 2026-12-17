use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EmptyTitleGroupsResponse {
    pub amount: i64,
    pub title_groups: Vec<models::TitleGroupHierarchyLite>,
}
