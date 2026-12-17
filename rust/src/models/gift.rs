use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gift {
    pub bonus_points: i64,
    pub freeleech_tokens: i32,
    pub id: i64,
    pub message: String,
    pub receiver_id: i32,
    pub sender_id: i32,
    pub sent_at: chrono::DateTime<chrono::FixedOffset>,
}
