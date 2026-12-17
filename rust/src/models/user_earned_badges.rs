use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserEarnedBadges {
    pub earned_badges: Vec<models::UserEarnedBadgeWithDetails>,
    pub user: models::UserLite,
}
