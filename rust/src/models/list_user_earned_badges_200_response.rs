use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ListUserEarnedBadges200Response {
    pub data: models::UserEarnedBadges,
    pub side_effects: Vec<models::SideEffect>,
}
