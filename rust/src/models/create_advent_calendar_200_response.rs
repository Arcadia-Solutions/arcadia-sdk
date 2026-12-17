use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateAdventCalendar200Response {
    pub data: models::AdventCalendar,
    pub side_effects: Vec<models::SideEffect>,
}
