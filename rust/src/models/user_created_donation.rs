use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedDonation {
    pub amount: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub donated_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub donated_by_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}
