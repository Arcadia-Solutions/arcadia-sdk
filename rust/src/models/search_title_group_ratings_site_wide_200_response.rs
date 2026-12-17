use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupRatingsSiteWide200Response {
    pub data: models::PaginatedResultsTitleGroupRatingWithTitleGroup,
    pub side_effects: Vec<models::SideEffect>,
}
