use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AwardUserBadge201Response {
    pub data: models::UserEarnedBadge,
    pub side_effects: Vec<models::SideEffect>,
}
