use serde::{Deserialize, Serialize};

/// sums of the rewards granted by every opening of a door
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdventCalendarDoorRewardTotals {
    pub bonus_points: i64,
    pub download_removed: i64,
    pub freeleech_tokens: i64,
    pub invitations: i64,
    pub upload: i64,
}
