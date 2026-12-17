use crate::models;
use serde::{Deserialize, Serialize};

/// Doors without an id are created, doors with an id are updated
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedAdventCalendarDoor {
    pub bonus_points_distribution: models::AdventCalendarRewardDistribution,
    pub bonus_points_max: i64,
    pub bonus_points_min: i64,
    pub download_removed_distribution: models::AdventCalendarRewardDistribution,
    pub download_removed_max: i64,
    pub download_removed_min: i64,
    pub duration_minutes: i32,
    pub freeleech_tokens_distribution: models::AdventCalendarRewardDistribution,
    pub freeleech_tokens_max: i64,
    pub freeleech_tokens_min: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    pub invitations_distribution: models::AdventCalendarRewardDistribution,
    pub invitations_max: i64,
    pub invitations_min: i64,
    /// shown above the passphrase input while the door can be opened
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked_message: Option<String>,
    pub name: String,
    pub opening_message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passphrase: Option<String>,
    pub staff_notes: String,
    pub upload_distribution: models::AdventCalendarRewardDistribution,
    pub upload_max: i64,
    pub upload_min: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
}
