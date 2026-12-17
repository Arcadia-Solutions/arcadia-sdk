use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditDonation200Response {
    pub data: models::Donation,
    pub side_effects: Vec<models::SideEffect>,
}
