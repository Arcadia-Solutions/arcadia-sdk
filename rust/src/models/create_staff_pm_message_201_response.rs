use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateStaffPmMessage201Response {
    pub data: models::StaffPmMessage,
    pub side_effects: Vec<models::SideEffect>,
}
