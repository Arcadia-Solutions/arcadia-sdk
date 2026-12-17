use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTorrents200Response {
    pub data: models::PaginatedResultsTitleGroupHierarchyLite,
    pub side_effects: Vec<models::SideEffect>,
}
