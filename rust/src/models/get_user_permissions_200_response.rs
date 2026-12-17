use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetUserPermissions200Response {
    pub data: Vec<models::UserPermission>,
    pub side_effects: Vec<models::SideEffect>,
}
