use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchDonationsResponse {
    pub page: i32,
    pub page_size: i32,
    pub results: Vec<models::DonationSearchResult>,
    pub total_amount: f64,
    pub total_items: i64,
    pub unique_donors_count: i64,
}
