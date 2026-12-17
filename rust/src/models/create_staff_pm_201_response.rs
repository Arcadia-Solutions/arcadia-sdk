use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateStaffPm201Response {
    pub data: models::StaffPm,
    pub side_effects: Vec<models::SideEffect>,
}
