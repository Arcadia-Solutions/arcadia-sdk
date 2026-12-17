use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetArtistTitleGroupsSubscriptions200Response {
    pub data: models::PaginatedResultsArtistSubscription,
    pub side_effects: Vec<models::SideEffect>,
}
