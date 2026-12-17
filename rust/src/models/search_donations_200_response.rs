use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchDonations200Response {
    pub data: models::SearchDonationsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
