use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupTagsLite200Response {
    pub data: models::PaginatedResultsTitleGroupTagLite,
    pub side_effects: Vec<models::SideEffect>,
}
