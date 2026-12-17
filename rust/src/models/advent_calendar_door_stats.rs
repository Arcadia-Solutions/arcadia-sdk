use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdventCalendarDoorStats {
    pub openers: models::PaginatedResultsAdventCalendarDoorOpener,
    /// amount of users who opened the door, regardless of the username filter
    pub opening_count: i64,
    pub reward_totals: models::AdventCalendarDoorRewardTotals,
}
