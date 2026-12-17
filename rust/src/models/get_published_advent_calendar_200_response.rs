use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetPublishedAdventCalendar200Response {
    pub data: models::PublishedAdventCalendar,
    pub side_effects: Vec<models::SideEffect>,
}
