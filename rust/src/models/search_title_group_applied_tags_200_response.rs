use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupAppliedTags200Response {
    pub data: models::PaginatedResultsTitleGroupAppliedTag,
    pub side_effects: Vec<models::SideEffect>,
}
