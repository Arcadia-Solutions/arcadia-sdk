use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdventCalendarDoorOpeningResult {
    pub bonus_points: i64,
    pub download_removed: i64,
    pub freeleech_tokens: i32,
    pub invitations: i32,
    pub opening_message: String,
    pub upload: i64,
}
