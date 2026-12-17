use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumSubCategoryThreadsSubscriptions200Response {
    pub data: models::PaginatedResultsForumSubCategorySubscription,
    pub side_effects: Vec<models::SideEffect>,
}
