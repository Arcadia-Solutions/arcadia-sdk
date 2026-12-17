use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DonationSearchResult {
    pub amount: f64,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLiteAvatar,
    pub created_by_id: i32,
    pub donated_at: chrono::DateTime<chrono::FixedOffset>,
    pub donated_by: models::UserLiteAvatar,
    pub donated_by_id: i32,
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}
