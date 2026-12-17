use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchArtists200Response {
    pub data: models::PaginatedResultsArtistSearchResult,
    pub side_effects: Vec<models::SideEffect>,
}
