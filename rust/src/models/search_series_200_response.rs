use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchSeries200Response {
    pub data: models::SeriesSearchResponse,
    pub side_effects: Vec<models::SideEffect>,
}
