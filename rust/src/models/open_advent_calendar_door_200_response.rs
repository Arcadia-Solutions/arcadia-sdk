use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OpenAdventCalendarDoor200Response {
    pub data: models::AdventCalendarDoorOpeningResult,
    pub side_effects: Vec<models::SideEffect>,
}
