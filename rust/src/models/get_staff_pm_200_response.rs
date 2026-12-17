use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetStaffPm200Response {
    pub data: models::StaffPmHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
