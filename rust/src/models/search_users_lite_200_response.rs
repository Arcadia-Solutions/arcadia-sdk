use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchUsersLite200Response {
    pub data: Vec<models::UserLite>,
    pub side_effects: Vec<models::SideEffect>,
}
