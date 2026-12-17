use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetAdventCalendarDoorStats200Response {
    pub data: models::AdventCalendarDoorStats,
    pub side_effects: Vec<models::SideEffect>,
}
