use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetCollageSubscriptions200Response {
    pub data: models::PaginatedResultsCollageSubscription,
    pub side_effects: Vec<models::SideEffect>,
}
