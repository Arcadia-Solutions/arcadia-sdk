use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditUserBadgeCategory200Response {
    pub data: models::UserBadgeCategory,
    pub side_effects: Vec<models::SideEffect>,
}
