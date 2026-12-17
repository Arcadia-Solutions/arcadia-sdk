use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTitleGroupCommentsSubscriptions200Response {
    pub data: models::PaginatedResultsTitleGroupSubscription,
    pub side_effects: Vec<models::SideEffect>,
}
