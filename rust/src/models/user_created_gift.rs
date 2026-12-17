use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedGift {
    pub bonus_points: i64,
    pub freeleech_tokens: i32,
    pub message: String,
    pub receiver_id: i32,
}
