use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditUserBadge200Response {
    pub data: models::UserBadge,
    pub side_effects: Vec<models::SideEffect>,
}
