use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserApplication {
    pub applied_from_ip: String,
    pub body: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub email: String,
    pub id: i64,
    pub referral: String,
    pub staff_note: String,
    pub status: models::UserApplicationStatus,
}
