use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchUserTitleGroupComments200Response {
    pub data: models::PaginatedResultsTitleGroupCommentWithLocation,
    pub side_effects: Vec<models::SideEffect>,
}
