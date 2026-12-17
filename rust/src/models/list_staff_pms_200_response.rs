use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ListStaffPms200Response {
    pub data: Vec<models::StaffPmOverview>,
    pub side_effects: Vec<models::SideEffect>,
}
