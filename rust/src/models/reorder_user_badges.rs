use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReorderUserBadges {
    pub badges: Vec<models::ReorderUserBadgeEntry>,
}
