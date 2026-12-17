use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchDonationsQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub donated_at_end: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub donated_at_start: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub donated_by_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by_column: Option<models::DonationOrderBy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by_direction: Option<models::OrderByDirection>,
    pub page: i32,
    pub page_size: i32,
}
