use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ListUserBadges200Response {
    pub data: Vec<models::UserBadgeListItem>,
    pub side_effects: Vec<models::SideEffect>,
}
