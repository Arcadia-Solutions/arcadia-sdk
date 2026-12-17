use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsAdventCalendarDoorOpenerResultsInner {
    pub bonus_points: i64,
    pub download_removed: i64,
    pub freeleech_tokens: i32,
    pub invitations: i32,
    pub opened_at: chrono::DateTime<chrono::FixedOffset>,
    pub upload: i64,
    pub user: models::UserLiteAvatar,
}
