use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchSeriesLite200Response {
    pub data: Vec<models::SeriesLite>,
    pub side_effects: Vec<models::SideEffect>,
}
