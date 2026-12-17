use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UserBadgeListItem {
    UserBadge(Box<models::UserBadge>),
    UserBadgeListItemOneOf(Box<models::UserBadgeListItemOneOf>),
}

impl Default for UserBadgeListItem {
    fn default() -> Self {
        Self::UserBadge(Default::default())
    }
}
